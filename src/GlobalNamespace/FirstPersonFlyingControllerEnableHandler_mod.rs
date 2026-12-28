use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FirstPersonFlyingControllerEnableHandler")]
cordl_type! {
    #[il2cpp("", "FirstPersonFlyingControllerEnableHandler", feature = "FirstPersonFlyingControllerEnableHandler")]
    class FirstPersonFlyingControllerEnableHandler: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _flyingController: __il::Gc<crate::GlobalNamespace::FirstPersonFlyingController>,
            pub _commandLineParserResult: crate::BGLib::DotnetExtension::CommandLine::CommandLineParserResult,
        }
        consts {
            kKeyToToggleFPFC: crate::UnityEngine::KeyCode = <crate::UnityEngine::KeyCode>::F11;
        }
        methods {
            inst fn InstallDependencies(commandLineParserResult: crate::BGLib::DotnetExtension::CommandLine::CommandLineParserResult);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_flyingControllerEnabled() -> bool;
            inst fn set_flyingControllerEnabled(value: bool);
        }
    }
}
