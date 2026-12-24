use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ISaberSwingRatingCounterDidChangeReceiver")]
cordl_type! {
    #[il2cpp("", "ISaberSwingRatingCounterDidChangeReceiver", feature = "ISaberSwingRatingCounterDidChangeReceiver")]
    interface ISaberSwingRatingCounterDidChangeReceiver, contract = ISaberSwingRatingCounterDidChangeReceiver_Methods {
        methods {
            virtual(0) fn HandleSaberSwingRatingCounterDidChange(saberSwingRatingCounter: __il::Gc<crate::GlobalNamespace::ISaberSwingRatingCounter>, rating: f32);
        }
    }
}
