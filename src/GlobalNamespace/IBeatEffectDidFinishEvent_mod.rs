use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IBeatEffectDidFinishEvent")]
cordl_type! {
    #[il2cpp("", "IBeatEffectDidFinishEvent", feature = "IBeatEffectDidFinishEvent")]
    interface IBeatEffectDidFinishEvent, contract = IBeatEffectDidFinishEvent_Methods {
        methods {
            virtual(0) fn HandleBeatEffectDidFinish(beatEffect: __il::Gc<crate::GlobalNamespace::BeatEffect>);
        }
    }
}
