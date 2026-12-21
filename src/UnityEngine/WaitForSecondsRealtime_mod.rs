use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+WaitForSecondsRealtime")]
cordl_type! {
    #[il2cpp("UnityEngine", "WaitForSecondsRealtime", feature = "UnityEngine+WaitForSecondsRealtime")]
    class WaitForSecondsRealtime: crate::UnityEngine::CustomYieldInstruction {
        fields {
            pub _waitTime_k__BackingField: f32,
            pub m_WaitUntilTime: f32,
        }
        methods {
            ctor fn New(_cordl_time: f32);
            virtual(8) fn Reset();
            inst fn _ctor(_cordl_time: f32) = ".ctor";
            virtual(7) fn get_keepWaiting() -> bool;
            inst fn get_waitTime() -> f32;
            inst fn set_waitTime(value: f32);
        }
    }
}
