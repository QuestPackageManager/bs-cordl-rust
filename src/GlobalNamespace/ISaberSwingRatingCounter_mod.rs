use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ISaberSwingRatingCounter")]
cordl_type! {
    #[il2cpp("", "ISaberSwingRatingCounter", feature = "ISaberSwingRatingCounter")]
    interface ISaberSwingRatingCounter, contract = ISaberSwingRatingCounter_Methods {
        methods {
            virtual(2) fn RegisterDidChangeReceiver(receiver: __il::Gc<crate::GlobalNamespace::ISaberSwingRatingCounterDidChangeReceiver>);
            virtual(3) fn RegisterDidFinishReceiver(receiver: __il::Gc<crate::GlobalNamespace::ISaberSwingRatingCounterDidFinishReceiver>);
            virtual(4) fn UnregisterDidChangeReceiver(receiver: __il::Gc<crate::GlobalNamespace::ISaberSwingRatingCounterDidChangeReceiver>);
            virtual(5) fn UnregisterDidFinishReceiver(receiver: __il::Gc<crate::GlobalNamespace::ISaberSwingRatingCounterDidFinishReceiver>);
            virtual(1) fn get_afterCutRating() -> f32;
            virtual(0) fn get_beforeCutRating() -> f32;
        }
    }
}
