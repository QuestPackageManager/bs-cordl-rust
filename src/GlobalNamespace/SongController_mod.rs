use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SongController")]
cordl_type! {
    #[il2cpp("", "SongController", feature = "SongController")]
    class SongController: crate::UnityEngine::MonoBehaviour, contract = SongController_Methods, marker = UnityObject {
        fields {
            pub songDidStartEvent: __il::Gc<crate::System::Action>,
            pub songDidFinishEvent: __il::Gc<crate::System::Action>,
        }
        methods {
            ctor fn New();
            abstract(5) fn PauseSong();
            abstract(6) fn ResumeSong();
            inst fn SendSongDidFinishEvent();
            inst fn SendSongDidStartEvent();
            abstract(4) fn StopSong();
            inst fn _ctor() = ".ctor";
            inst fn add_songDidFinishEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_songDidStartEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_songDidFinishEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_songDidStartEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
