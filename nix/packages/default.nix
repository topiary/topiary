{
  callPackageNoOverrides,
  advisory-db,
  craneLib,
  prefetchLanguagesFile,
  prefetchLanguagesNickelFile,
  cargoProfile ? "release",
  runBenchmark ? true,
  sourceDateEpoch ? null,
}:

let
  binPkgs = callPackageNoOverrides ./bin.nix { };

  topiaryPkgs = callPackageNoOverrides ./topiary.nix {
    inherit
      advisory-db
      craneLib
      prefetchLanguagesFile
      prefetchLanguagesNickelFile
      cargoProfile
      runBenchmark
      sourceDateEpoch
      ;
  };
in

{
  inherit topiaryPkgs binPkgs;
}
