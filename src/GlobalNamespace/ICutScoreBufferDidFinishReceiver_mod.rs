use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ICutScoreBufferDidFinishReceiver")]
cordl_type! {
    #[il2cpp("", "ICutScoreBufferDidFinishReceiver", feature = "ICutScoreBufferDidFinishReceiver")]
    interface ICutScoreBufferDidFinishReceiver, contract = ICutScoreBufferDidFinishReceiver_Methods {
        methods {
            virtual(0) fn HandleCutScoreBufferDidFinish(cutScoreBuffer: __il::Gc<crate::GlobalNamespace::CutScoreBuffer>);
        }
    }
}
