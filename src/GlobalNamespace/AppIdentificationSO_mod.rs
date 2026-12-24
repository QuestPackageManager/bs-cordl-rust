use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AppIdentificationSO")]
cordl_type! {
    #[il2cpp("", "AppIdentificationSO", feature = "AppIdentificationSO")]
    class AppIdentificationSO: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IAppIdentification,
        }
        fields {
            pub _appId: u64,
            pub _graphAppId: u64,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_appId() -> u64;
            inst fn get_graphAppId() -> u64;
        }
    }
}
