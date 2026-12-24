use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerBadgesModelSO")]
cordl_type! {
    #[il2cpp("", "MultiplayerBadgesModelSO", feature = "MultiplayerBadgesModelSO")]
    class MultiplayerBadgesModelSO: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub _positiveBadges: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::MultiplayerBadgeDataSO>>>,
            pub _negativeBadges: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::MultiplayerBadgeDataSO>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_negativeBadges() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::MultiplayerBadgeDataSO>>>;
            inst fn get_positiveBadges() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::MultiplayerBadgeDataSO>>>;
        }
    }
}
