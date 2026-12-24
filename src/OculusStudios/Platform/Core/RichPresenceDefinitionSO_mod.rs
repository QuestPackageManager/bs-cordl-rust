use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+Platform+Core+RichPresenceDefinitionSO")]
cordl_type! {
    #[il2cpp("OculusStudios.Platform.Core", "RichPresenceDefinitionSO", feature = "OculusStudios+Platform+Core+RichPresenceDefinitionSO")]
    class RichPresenceDefinitionSO: crate::UnityEngine::ScriptableObject, contract = RichPresenceDefinitionSO_Methods, marker = UnityObject {
        implements {
            crate::OculusStudios::Platform::Core::IRichPresenceDefinition,
        }
        fields {
            pub _id: __il::Gc<__il::Il2CppString>,
            pub _activity: __il::Gc<__il::Il2CppString>,
            pub _imageIdSmall: __il::Gc<__il::Il2CppString>,
            pub _imageIdLarge: __il::Gc<__il::Il2CppString>,
        }
        methods {
            abstract(9) fn CreateRuntime() -> crate::OculusStudios::Platform::Core::RichPresenceRuntimeInstance;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_activity() -> __il::Gc<__il::Il2CppString>;
            inst fn get_id() -> __il::Gc<__il::Il2CppString>;
            inst fn get_imageIdLarge() -> __il::Gc<__il::Il2CppString>;
            inst fn get_imageIdSmall() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
