use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+Profiling+EngineEmitter")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Profiling", "EngineEmitter", feature = "UnityEngine+ResourceManagement+Profiling+EngineEmitter")]
    class EngineEmitter: __il::Il2CppObject {
        implements {
            crate::UnityEngine::ResourceManagement::Profiling::IProfilerEmitter,
        }
        methods {
            inst fn EmitFrameMetaData(id: crate::System::Guid, tag: i32, data: __il::Gc<crate::System::Array>);
            inst fn InitialiseCallbacks(d: __il::Gc<crate::System::Action_1<f32>>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_IsEnabled() -> bool;
        }
    }
}
