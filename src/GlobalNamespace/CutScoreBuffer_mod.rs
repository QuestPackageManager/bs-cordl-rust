use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CutScoreBuffer")]
cordl_type! {
    #[il2cpp("", "CutScoreBuffer", feature = "CutScoreBuffer")]
    class CutScoreBuffer: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IReadonlyCutScoreBuffer,
            crate::GlobalNamespace::ISaberSwingRatingCounterDidChangeReceiver,
            crate::GlobalNamespace::ISaberSwingRatingCounterDidFinishReceiver,
        }
        fields {
            pub _saberSwingRatingCounter: __il::Gc<crate::GlobalNamespace::SaberSwingRatingCounter>,
            pub _noteCutInfo: crate::GlobalNamespace::NoteCutInfo,
            pub _noteScoreDefinition: __il::Gc<crate::GlobalNamespace::ScoreModel_NoteScoreDefinition>,
            pub _afterCutScore: i32,
            pub _beforeCutScore: i32,
            pub _centerDistanceCutScore: i32,
            pub _initialized: bool,
            pub _isFinished: bool,
            pub _didFinishEvent: __il::Gc<crate::GlobalNamespace::LazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::ICutScoreBufferDidFinishReceiver>>>,
            pub _didChangeEvent: __il::Gc<crate::GlobalNamespace::LazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::ICutScoreBufferDidChangeReceiver>>>,
        }
        methods {
            inst fn HandleSaberSwingRatingCounterDidChange(swingRatingCounter: __il::Gc<crate::GlobalNamespace::ISaberSwingRatingCounter>, rating: f32);
            inst fn HandleSaberSwingRatingCounterDidFinish(swingRatingCounter: __il::Gc<crate::GlobalNamespace::ISaberSwingRatingCounter>);
            inst fn Init(noteCutInfo: __il::ByRef<crate::GlobalNamespace::NoteCutInfo>) -> bool;
            ctor fn New();
            inst fn RefreshScores();
            inst fn RegisterDidChangeReceiver(receiver: __il::Gc<crate::GlobalNamespace::ICutScoreBufferDidChangeReceiver>);
            inst fn RegisterDidFinishReceiver(receiver: __il::Gc<crate::GlobalNamespace::ICutScoreBufferDidFinishReceiver>);
            inst fn UnregisterDidChangeReceiver(receiver: __il::Gc<crate::GlobalNamespace::ICutScoreBufferDidChangeReceiver>);
            inst fn UnregisterDidFinishReceiver(receiver: __il::Gc<crate::GlobalNamespace::ICutScoreBufferDidFinishReceiver>);
            inst fn _ctor() = ".ctor";
            inst fn get_afterCutScore() -> i32;
            inst fn get_afterCutSwingRating() -> f32;
            inst fn get_beforeCutScore() -> i32;
            inst fn get_beforeCutSwingRating() -> f32;
            inst fn get_centerDistanceCutScore() -> i32;
            inst fn get_cutScore() -> i32;
            inst fn get_executionOrder() -> i32;
            inst fn get_isFinished() -> bool;
            inst fn get_maxPossibleCutScore() -> i32;
            inst fn get_noteCutInfo() -> crate::GlobalNamespace::NoteCutInfo;
            inst fn get_noteScoreDefinition() -> __il::Gc<crate::GlobalNamespace::ScoreModel_NoteScoreDefinition>;
        }
    }
}
