use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_Unity+Scripting+LifecycleManagement+AutoStaticsCleanupOnCodeReloadAttribute"
)]
cordl_type! {
    #[il2cpp("Unity.Scripting.LifecycleManagement", "AutoStaticsCleanupOnCodeReloadAttribute", feature = "Unity+Scripting+LifecycleManagement+AutoStaticsCleanupOnCodeReloadAttribute")]
    class AutoStaticsCleanupOnCodeReloadAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
