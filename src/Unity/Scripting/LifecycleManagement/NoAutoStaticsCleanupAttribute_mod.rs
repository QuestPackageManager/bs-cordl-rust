use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Scripting+LifecycleManagement+NoAutoStaticsCleanupAttribute")]
cordl_type! {
    #[il2cpp("Unity.Scripting.LifecycleManagement", "NoAutoStaticsCleanupAttribute", feature = "Unity+Scripting+LifecycleManagement+NoAutoStaticsCleanupAttribute")]
    class NoAutoStaticsCleanupAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
