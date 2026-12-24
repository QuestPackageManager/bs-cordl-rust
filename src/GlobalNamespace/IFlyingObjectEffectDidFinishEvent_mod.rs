use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IFlyingObjectEffectDidFinishEvent")]
cordl_type! {
    #[il2cpp("", "IFlyingObjectEffectDidFinishEvent", feature = "IFlyingObjectEffectDidFinishEvent")]
    interface IFlyingObjectEffectDidFinishEvent, contract = IFlyingObjectEffectDidFinishEvent_Methods {
        methods {
            virtual(0) fn HandleFlyingObjectEffectDidFinish(flyingObjectEffect: __il::Gc<crate::GlobalNamespace::FlyingObjectEffect>);
        }
    }
}
