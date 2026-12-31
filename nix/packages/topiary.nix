{
  pkgs,
  advisory-db,
  craneLib,
  prefetchLanguagesFile,
  prefetchLanguagesNickelFile,

  cargoProfile ? "release",
  runBenchmark ? true,
  sourceDateEpoch ? null,
}:

let
  inherit (pkgs.lib)
    fileset
    optional
    optionals
    optionalString
    makeOverridable
    ;

  # Inject `CARGO_PROFILE` into every derivation built on top of `mkCargoDerivation`
  craneLib' = craneLib.overrideScope (
    _final: prev: {
      mkCargoDerivation = args: prev.mkCargoDerivation ({ CARGO_PROFILE = cargoProfile; } // args);
      stdenvSelector =
        p: if p.stdenv.hostPlatform.isLinux then p.stdenvAdapters.useMoldLinker p.stdenv else p.stdenv;
    }
  );

  # NOTE For WASIp3 support, we need Rust 1.100 or later. As of writing,
  # this isn't in nixpkgs so we override from rust-overlay.
  craneLibWasm = craneLib'.overrideToolchain (
    p:
    p.rust-bin.stable."1.100.1".default.override {
      targets = [
        "wasm32-unknown-unknown"
        "wasm32-wasip2"
        "wasm32-wasip3"
      ];
    }
  );

  commonArgs = {
    pname = "topiary";

    src = fileset.toSource {
      root = ../..;
      fileset = fileset.unions [
        ../.
        ../../.cargo
        ../../Cargo.lock
        ../../Cargo.toml
        ../../examples
        ../../languages.ncl
        ../../topiary-cli
        ../../topiary-config
        ../../topiary-lsp
        ../../topiary-core
        ../../topiary-queries
        ../../topiary-resolver
        ../../topiary-tree-sitter-facade
      ];
    };

    nativeBuildInputs =
      with pkgs;
      [
        binaryen
        wasm-bindgen-cli
        pkg-config
      ]
      ++ optionals stdenv.hostPlatform.isDarwin [
        libiconv
      ];

    buildInputs = with pkgs; [
      openssl.dev
    ];
  };

  wasmArgs =
    target:
    let
      t = builtins.replaceStrings [ "-" ] [ "_" ] "wasm32-${target}";
    in
    commonArgs
    // {
      pname = "topiary-core-wasm32-${target}";

      CARGO_BUILD_TARGET = "wasm32-${target}";

      # We need LLVM 23 for wasm32-wasip3 support
      "CC_${t}" = "${pkgs.llvmPackages_23.clang-unwrapped}/bin/clang";
      "AR_${t}" = "${pkgs.llvmPackages_23.bintools-unwrapped}/bin/llvm-ar";

      cargoExtraArgs = "-p topiary-core --locked";

      doCheck = false;
    }
    // pkgs.lib.optionalAttrs (pkgs.lib.hasPrefix "wasi" target) {
      # The wasip1 headers work fine for both wasip2 and wasip3
      "CFLAGS_${t}" = "-isystem ${pkgs.pkgsCross.wasi32.wasilibc.dev}/include/wasm32-wasip1";
    };

  prepareTopiaryDefaultConfiguration = ''
    cp ${prefetchLanguagesNickelFile ../../topiary-config/languages.ncl} topiary-config/languages.ncl
  '';

  cargoArtifacts = craneLib'.buildDepsOnly commonArgs;

  wasmCargoArtifacts = target: craneLibWasm.buildDepsOnly (wasmArgs target);

  wasmCore =
    target:
    craneLibWasm.cargoBuild (wasmArgs target // { cargoArtifacts = wasmCargoArtifacts target; });

  workspace-tests = craneLib'.cargoNextest (
    commonArgs
    // {
      inherit cargoArtifacts;
      CARGO_PROFILE = "dev";
      pname = "topiary-workspace-tests";
      cargoExtraArgs = "--locked";
      cargoNextestExtraArgs = "--workspace --all-features";
      preConfigurePhases = [ "prepareTopiaryDefaultConfiguration" ];
      inherit prepareTopiaryDefaultConfiguration;
    }
  );

  # `cargo nextest` does not run doctests
  workspace-doctests = craneLib'.cargoDocTest (
    commonArgs
    // {
      inherit cargoArtifacts;
      pname = "topiary-workspace-doctests";
      cargoExtraArgs = "--workspace --all-features --locked";
      preConfigurePhases = [ "prepareTopiaryDefaultConfiguration" ];
      inherit prepareTopiaryDefaultConfiguration;
    }
  );

  clippy = craneLib'.cargoClippy (
    commonArgs
    // {
      inherit cargoArtifacts;

      cargoExtraArgs = "--workspace --all-features --locked";
      cargoClippyExtraArgs = "--all-targets -- --deny warnings";
    }
  );

  # Check core without default features so that minimal consumers (e.g.,
  # WASM) are covered (see #1355)
  clippy-no-defaults = craneLib'.cargoClippy (
    commonArgs
    // {
      inherit cargoArtifacts;

      pname = "topiary-core-no-defaults";
      cargoExtraArgs = "-p topiary-core --no-default-features --locked";
      cargoClippyExtraArgs = "--all-targets -- --deny warnings";
    }
  );

  fmt = craneLib'.cargoFmt commonArgs;

  audit = craneLib'.cargoAudit (
    commonArgs
    // {
      inherit advisory-db;

      # A minimal source, rather than commonArgs' src, so that
      # cargo-audit sees its configuration without audit.toml changes
      # invalidating the sources of every other derivation.
      src = fileset.toSource {
        root = ../..;
        fileset = fileset.unions [
          ../../Cargo.lock
          ../../.cargo/audit.toml
        ];
      };
    }
  );

  benchmark =
    if runBenchmark then
      craneLib'.buildPackage (
        commonArgs
        // {
          inherit cargoArtifacts;
          cargoTestCommand = "cargo bench --profile ${cargoProfile}";
          preConfigurePhases = [ "prepareTopiaryDefaultConfiguration" ];
          inherit prepareTopiaryDefaultConfiguration;
        }
      )
    else
      pkgs.runCommand "topiary-benchmark-skipped" { } "touch $out";

  client-app = craneLib'.buildPackage (
    commonArgs
    // {
      inherit cargoArtifacts;
      pname = "client-app";
      cargoExtraArgs = "-p client-app";
    }
  );

  topiary-core = craneLib'.buildPackage (
    commonArgs
    // {
      inherit cargoArtifacts;
      pname = "topiary-core";
      cargoExtraArgs = "-p topiary-core";
      preConfigurePhases = [ "prepareTopiaryDefaultConfiguration" ];
      inherit prepareTopiaryDefaultConfiguration;
    }
  );

  topiary-core-wasm = wasmCore "unknown-unknown";
  topiary-core-wasip2 = wasmCore "wasip2";
  topiary-core-wasip3 = wasmCore "wasip3";

  topiary-cli = makeOverridable (
    {
      prefetchGrammars ? false,
    }:
    craneLib'.buildPackage (
      commonArgs
      // {
        inherit cargoArtifacts;
        pname = "topiary";
        cargoExtraArgs = "-p topiary-cli";

        checkPhaseCargoCommand = "cargo nextest run -p topiary-cli --no-default-features --cargo-profile ${cargoProfile}";
        nativeBuildInputs = commonArgs.nativeBuildInputs ++ [ pkgs.cargo-nextest ];

        preConfigurePhases = optional prefetchGrammars "prepareTopiaryDefaultConfiguration";
        inherit prepareTopiaryDefaultConfiguration;

        postInstall = ''
          mkdir -p $out/share/queries
          cp -r topiary-queries/queries/* $out/share/queries
        '';

        # Set TOPIARY_LANGUAGE_DIR to the Nix store
        # for the build
        TOPIARY_LANGUAGE_DIR = "${placeholder "out"}/share/queries";

        # Set TOPIARY_LANGUAGE_DIR to the working directory
        # in a development shell
        shellHook = ''
          export TOPIARY_LANGUAGE_DIR=$PWD/queries
        '';

        meta.mainProgram = "topiary";
      }
    )
  ) { };

  topiary-queries = craneLib'.buildPackage (
    commonArgs
    // {
      pname = "topiary-queries";
      cargoExtraArgs = "-p topiary-queries";
      postInstall = ''
        mkdir -p $out/share/queries
        cp -r --no-preserve=mode topiary-queries/queries/* $out/share/queries
      '';
    }
  );

  mdbook-madman =
    let
      src = pkgs.fetchCrate {
        pname = "mdbook-madman";
        version = "0.1.0";
        hash = "sha256-FOVnXb+SFsRPXX+3Ju9F0SXki/AjFZ/Sxxxzr2U99Yo=";
      };
      cargoArtifacts = craneLib'.buildDepsOnly {
        inherit src;
        pname = "mdbook-madman";
        version = "0.1.0";
      };
    in
    craneLib'.buildPackage {
      inherit src cargoArtifacts;
      pname = "mdbook-madman";
      version = "0.1.0";

      meta = {
        description = "An mdBook renderer for manpages";
        mainProgram = "mdbook-madman";
      };
    };

  topiary-book = pkgs.stdenv.mkDerivation {
    pname = "topiary-book";
    version = "1.0";

    src = fileset.toSource {
      root = ../..;
      fileset = fileset.unions [
        ../../docs/book
        ../.
      ];
    };

    nativeBuildInputs = [ pkgs.mdbook ];

    buildPhase = ''
      cd docs/book
      mdbook build
    '';

    # The book has more than one output, so mdBook writes each to its own
    # subdirectory. Only the HTML is wanted here; the manpages are built
    # by topiary-manpages, so the madman renderer isn't needed (it's
    # optional, in book.toml).
    installPhase = ''
      mkdir -p $out
      cp -r book/html/* $out
    '';
  };

  # The manpages are rendered from the Topiary Book's CLI chapters; see
  # [output.madman] in its book.toml
  topiary-manpages = pkgs.stdenv.mkDerivation {
    pname = "topiary-manpages";
    inherit (topiary-cli) version;

    src = fileset.toSource {
      root = ../..;
      fileset = ../../docs/book;
    };

    nativeBuildInputs = [
      pkgs.mdbook
      mdbook-madman
    ];

    # SOURCE_DATE_EPOCH dates the manpages. It's set here, rather than as
    # an attribute, so that stdenv's default can't take precedence.
    buildPhase = ''
      set -o pipefail
      cd docs/book

      ${optionalString (sourceDateEpoch != null) ''
        export SOURCE_DATE_EPOCH=${toString sourceDateEpoch}
      ''}
      export MDBOOK_OUTPUT__MADMAN__SOURCE="Topiary ${topiary-cli.version}"
      mdbook build 2>&1 | tee build.log

      if grep WARN build.log; then
        echo "Rendering the Topiary Book produced warnings" >&2
        exit 1
      fi
    '';

    # Nix compresses the manpages itself
    installPhase = ''
      install -Dm644 book/madman/topiary.1 $out/share/man/man1/topiary.1
    '';

    meta = {
      description = "Topiary manpages";
    };
  };

  topiary-docker =
    let
      cli = topiary-cli.override { prefetchGrammars = true; };
    in
    pkgs.dockerTools.buildLayeredImage {
      name = "topiary";
      tag = "latest";

      contents = [
        cli
        pkgs.dockerTools.caCertificates
      ];

      config = {
        Entrypoint = [ "${cli}/bin/topiary" ];
        Labels = {
          "org.opencontainers.image.source" = "https://github.com/topiary/topiary";
          "org.opencontainers.image.description" = "A general code formatter based on Tree-sitter";
        };
      };
    };

in
{
  inherit
    # passthru
    clippy
    clippy-no-defaults
    fmt
    audit
    benchmark
    workspace-tests
    workspace-doctests
    client-app
    topiary-core
    topiary-core-wasm
    topiary-core-wasip2
    topiary-core-wasip3
    topiary-cli
    topiary-docker
    topiary-queries
    topiary-book
    topiary-manpages
    mdbook-madman
    ;

  default = topiary-cli;
}
