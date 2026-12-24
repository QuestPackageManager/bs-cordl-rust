use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ISaberSwingRatingCounterDidFinishReceiver")]
cordl_type! {
    #[il2cpp("", "ISaberSwingRatingCounterDidFinishReceiver", feature = "ISaberSwingRatingCounterDidFinishReceiver")]
    interface ISaberSwingRatingCounterDidFinishReceiver, contract = ISaberSwingRatingCounterDidFinishReceiver_Methods {
        methods {
            virtual(0) fn HandleSaberSwingRatingCounterDidFinish(saberSwingRatingCounter: __il::Gc<crate::GlobalNamespace::ISaberSwingRatingCounter>);
        }
    }
}
