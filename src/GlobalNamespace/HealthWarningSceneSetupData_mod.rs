use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HealthWarningSceneSetupData")]
cordl_type! {
    #[il2cpp("", "HealthWarningSceneSetupData", feature = "HealthWarningSceneSetupData")]
    class HealthWarningSceneSetupData: crate::GlobalNamespace::SceneSetupData {
        fields {
            pub taskCompletionSource: __il::Gc<crate::System::Threading::Tasks::TaskCompletionSource_1<bool>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
