use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+LoadSceneRelationship")]
cordl_type! {
    #[il2cpp("Zenject", "LoadSceneRelationship")]
    enum LoadSceneRelationship: i32 {
        Child = 1i32,
        None = 0i32,
        Sibling = 2i32,
    }
}
