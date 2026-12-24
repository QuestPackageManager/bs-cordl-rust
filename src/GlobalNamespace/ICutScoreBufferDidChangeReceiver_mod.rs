use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ICutScoreBufferDidChangeReceiver")]
cordl_type! {
    #[il2cpp("", "ICutScoreBufferDidChangeReceiver", feature = "ICutScoreBufferDidChangeReceiver")]
    interface ICutScoreBufferDidChangeReceiver, contract = ICutScoreBufferDidChangeReceiver_Methods {
        methods {
            virtual(0) fn HandleCutScoreBufferDidChange(cutScoreBuffer: __il::Gc<crate::GlobalNamespace::CutScoreBuffer>);
        }
    }
}
