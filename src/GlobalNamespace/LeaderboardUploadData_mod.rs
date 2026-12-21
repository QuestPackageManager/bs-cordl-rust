use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LeaderboardUploadData")]
cordl_type! {
    #[il2cpp("", "LeaderboardUploadData", feature = "LeaderboardUploadData")]
    class LeaderboardUploadData: __il::Il2CppObject {
        fields {
            pub playerName: __il::Gc<__il::Il2CppString>,
            pub playerId: __il::Gc<__il::Il2CppString>,
            pub score: __il::Gc<__il::Il2CppString>,
            pub leaderboardId: __il::Gc<__il::Il2CppString>,
            pub songName: __il::Gc<__il::Il2CppString>,
            pub songSubName: __il::Gc<__il::Il2CppString>,
            pub authorName: __il::Gc<__il::Il2CppString>,
            pub bpm: __il::Gc<__il::Il2CppString>,
            pub difficulty: __il::Gc<__il::Il2CppString>,
            pub infoHash: __il::Gc<__il::Il2CppString>,
            pub modifiers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            ctor fn New(playerName: __il::Gc<__il::Il2CppString>, playerId: __il::Gc<__il::Il2CppString>, score: __il::Gc<__il::Il2CppString>, leaderboardId: __il::Gc<__il::Il2CppString>, songName: __il::Gc<__il::Il2CppString>, songSubName: __il::Gc<__il::Il2CppString>, authorName: __il::Gc<__il::Il2CppString>, bpm: __il::Gc<__il::Il2CppString>, difficulty: __il::Gc<__il::Il2CppString>, infoHash: __il::Gc<__il::Il2CppString>, modifiers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>);
            inst fn _ctor(playerName: __il::Gc<__il::Il2CppString>, playerId: __il::Gc<__il::Il2CppString>, score: __il::Gc<__il::Il2CppString>, leaderboardId: __il::Gc<__il::Il2CppString>, songName: __il::Gc<__il::Il2CppString>, songSubName: __il::Gc<__il::Il2CppString>, authorName: __il::Gc<__il::Il2CppString>, bpm: __il::Gc<__il::Il2CppString>, difficulty: __il::Gc<__il::Il2CppString>, infoHash: __il::Gc<__il::Il2CppString>, modifiers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>) = ".ctor";
        }
    }
}
