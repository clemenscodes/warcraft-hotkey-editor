{
  callPackage,
  craneLibrary,
  crateSource,
  crates,
  gates,
  lib,
  outputNames,
  self,
}:
let
  inherit (lib)
    attrNames
    concatMap
    hasInfix
    listToAttrs
    mapAttrsToList
    nameValuePair
    optionalAttrs
    ;
  testSetting = builtins.readFile "${self}/.config/nextest.toml";
  isEndToEnd = crate: hasInfix "package(=${crate.name})" testSetting;
  checkSetting =
    crate:
    {
      inputs = [ ];
      environment = { };
      features = [ ];
      tools = [ ];
      coverageEnvironment = { };
    }
    // optionalAttrs (crate ? check) (callPackage crate.check { });
  composeChecks =
    prefix: composeCheck:
    listToAttrs (map (crate: nameValuePair "${prefix}${crate.name}" (composeCheck crate)) crates);
  crateChecks = composeChecks "" (
    crate:
    callPackage ./crate {
      inherit craneLibrary;
      inherit (crate) name;
      inherit (checkSetting crate)
        inputs
        environment
        features
        tools
        ;
      endToEnd = isEndToEnd crate;
      source = crateSource crate;
    }
  );
  coverageChecks = composeChecks "coverage-" (
    crate:
    callPackage ./coverage {
      inherit craneLibrary gates;
      inherit (crate) name;
      inherit (checkSetting crate) inputs features tools;
      environment = (checkSetting crate).environment // (checkSetting crate).coverageEnvironment;
      source = crateSource (crate // { paths = crate.paths ++ [ "gates.toml" ]; });
    }
  );
  compilationChecks = listToAttrs (
    concatMap (
      crate:
      mapAttrsToList (
        targetName: targetTriple:
        nameValuePair "compilation-${targetName}-${crate.name}" (
          callPackage ./compilation {
            inherit craneLibrary targetTriple;
            inherit (crate) name;
            source = crateSource crate;
          }
        )
      ) (crate.compilationTargets or { })
    ) crates
  );
  crateOutputs = crateChecks // coverageChecks // compilationChecks;
in
crateOutputs
// {
  gates = callPackage ./gates {
    inherit craneLibrary gates self;
    outputNames = outputNames ++ map (name: "${name} check") (attrNames crateOutputs ++ [ "gates" ]);
  };
}
