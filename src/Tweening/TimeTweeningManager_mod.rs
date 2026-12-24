use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Tweening+TimeTweeningManager")]
cordl_type! {
    #[il2cpp("Tweening", "TimeTweeningManager", feature = "Tweening+TimeTweeningManager")]
    class TimeTweeningManager: crate::Tweening::TweeningManager, marker = UnityObject {
        methods {
            virtual(4) fn GetTime() -> f32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
