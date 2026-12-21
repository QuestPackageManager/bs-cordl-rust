use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+RuntimeElement")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "RuntimeElement", feature = "UnityEngine+Timeline+RuntimeElement")]
    class RuntimeElement: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Timeline::IInterval,
        }
        fields {
            pub _intervalBit_k__BackingField: i32,
        }
        methods {
            virtual(10) fn DisableAt(localTime: f64, rootDuration: f64, frameData: crate::UnityEngine::Playables::FrameData);
            virtual(9) fn EvaluateAt(localTime: f64, frameData: crate::UnityEngine::Playables::FrameData);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_intervalBit() -> i32;
            virtual(7) fn get_intervalEnd() -> i64;
            virtual(6) fn get_intervalStart() -> i64;
            virtual(8) fn set_enable(value: bool);
            inst fn set_intervalBit(value: i32);
        }
    }
}
