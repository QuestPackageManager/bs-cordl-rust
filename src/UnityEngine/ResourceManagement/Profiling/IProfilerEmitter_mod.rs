use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+Profiling+IProfilerEmitter")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Profiling", "IProfilerEmitter", feature = "UnityEngine+ResourceManagement+Profiling+IProfilerEmitter")]
    interface IProfilerEmitter, contract = IProfilerEmitter_Methods {
        methods {
            virtual(1) fn EmitFrameMetaData(id: crate::System::Guid, tag: i32, data: __il::Gc<crate::System::Array>);
            virtual(2) fn InitialiseCallbacks(onLateUpdateDelegate: __il::Gc<crate::System::Action_1<f32>>);
            virtual(0) fn get_IsEnabled() -> bool;
        }
    }
}
