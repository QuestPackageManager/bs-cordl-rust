use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ListViewDraggerExtension")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ListViewDraggerExtension", feature = "UnityEngine+UIElements+ListViewDraggerExtension")]
    class ListViewDraggerExtension: __il::Il2CppObject {
        methods {
            static fn GetRecycledItemFromId(listView: __il::Gc<crate::UnityEngine::UIElements::BaseVerticalCollectionView>, id: i32) -> __il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>;
            static fn GetRecycledItemFromIndex(listView: __il::Gc<crate::UnityEngine::UIElements::BaseVerticalCollectionView>, index: i32) -> __il::Gc<crate::UnityEngine::UIElements::ReusableCollectionItem>;
        }
    }
}
