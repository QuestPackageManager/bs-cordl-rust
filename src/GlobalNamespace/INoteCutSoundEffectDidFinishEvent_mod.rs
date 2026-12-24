use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_INoteCutSoundEffectDidFinishEvent")]
cordl_type! {
    #[il2cpp("", "INoteCutSoundEffectDidFinishEvent", feature = "INoteCutSoundEffectDidFinishEvent")]
    interface INoteCutSoundEffectDidFinishEvent, contract = INoteCutSoundEffectDidFinishEvent_Methods {
        methods {
            virtual(0) fn HandleNoteCutSoundEffectDidFinish(noteCutSoundEffect: __il::Gc<crate::GlobalNamespace::NoteCutSoundEffect>);
        }
    }
}
