use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Subsystem")]
cordl_type! {
    #[il2cpp("UnityEngine", "Subsystem", feature = "UnityEngine+Subsystem")]
    class Subsystem: __il::Il2CppObject, contract = Subsystem_Methods {
        implements {
            crate::UnityEngine::ISubsystem,
        }
        methods {
            inst fn Destroy();
            ctor fn New();
            abstract(9) fn OnDestroy();
            abstract(7) fn Start();
            abstract(8) fn Stop();
            inst fn _ctor() = ".ctor";
        }
    }
}
