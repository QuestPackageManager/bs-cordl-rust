use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IReadonlyCutScoreBuffer")]
cordl_type! {
    #[il2cpp("", "IReadonlyCutScoreBuffer", feature = "IReadonlyCutScoreBuffer")]
    interface IReadonlyCutScoreBuffer, contract = IReadonlyCutScoreBuffer_Methods {
        methods {
            virtual(10) fn RegisterDidChangeReceiver(receiver: __il::Gc<crate::GlobalNamespace::ICutScoreBufferDidChangeReceiver>);
            virtual(11) fn RegisterDidFinishReceiver(receiver: __il::Gc<crate::GlobalNamespace::ICutScoreBufferDidFinishReceiver>);
            virtual(12) fn UnregisterDidChangeReceiver(receiver: __il::Gc<crate::GlobalNamespace::ICutScoreBufferDidChangeReceiver>);
            virtual(13) fn UnregisterDidFinishReceiver(receiver: __il::Gc<crate::GlobalNamespace::ICutScoreBufferDidFinishReceiver>);
            virtual(4) fn get_afterCutScore() -> i32;
            virtual(9) fn get_afterCutSwingRating() -> f32;
            virtual(2) fn get_beforeCutScore() -> i32;
            virtual(8) fn get_beforeCutSwingRating() -> f32;
            virtual(3) fn get_centerDistanceCutScore() -> i32;
            virtual(1) fn get_cutScore() -> i32;
            virtual(5) fn get_isFinished() -> bool;
            virtual(0) fn get_maxPossibleCutScore() -> i32;
            virtual(7) fn get_noteCutInfo() -> crate::GlobalNamespace::NoteCutInfo;
            virtual(6) fn get_noteScoreDefinition() -> __il::Gc<crate::GlobalNamespace::ScoreModel_NoteScoreDefinition>;
        }
    }
}
