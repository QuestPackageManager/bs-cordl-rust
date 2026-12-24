use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+RuntimeElement")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "RuntimeElement", feature = "UnityEngine+Timeline+RuntimeElement")]
    class RuntimeElement: __il::Il2CppObject, contract = RuntimeElement_Methods {
        implements {
            crate::UnityEngine::Timeline::IInterval,
        }
        fields {
            pub _intervalBit_k__BackingField: i32,
        }
        methods {
            abstract(10) fn DisableAt(localTime: f64, rootDuration: f64, frameData: crate::UnityEngine::Playables::FrameData);
            abstract(9) fn EvaluateAt(localTime: f64, frameData: crate::UnityEngine::Playables::FrameData);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_intervalBit() -> i32;
            abstract(7) fn get_intervalEnd() -> i64;
            abstract(6) fn get_intervalStart() -> i64;
            abstract(8) fn set_enable(value: bool);
            inst fn set_intervalBit(value: i32);
        }
    }
}
