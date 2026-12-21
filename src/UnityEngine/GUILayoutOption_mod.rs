use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+GUILayoutOption")]
cordl_type! {
    #[il2cpp("UnityEngine", "GUILayoutOption", feature = "UnityEngine+GUILayoutOption")]
    class GUILayoutOption: __il::Il2CppObject {
        fields {
            pub _cordl_type: crate::UnityEngine::GUILayoutOption_Type,
            pub value: __il::Gc<__il::Il2CppObject>,
        }
        types {
            #[cfg(feature = "UnityEngine+GUILayoutOption+Type")]
            pub Type = crate::UnityEngine::GUILayoutOption_Type;
        }
        methods {
            ctor fn New(_cordl_type: crate::UnityEngine::GUILayoutOption_Type, value: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(_cordl_type: crate::UnityEngine::GUILayoutOption_Type, value: __il::Gc<__il::Il2CppObject>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+GUILayoutOption+Type")]
cordl_type! {
    #[il2cpp("UnityEngine", "GUILayoutOption/Type")]
    enum GUILayoutOption_Type: i32 {
        alignEnd = 10i32,
        alignJustify = 11i32,
        alignMiddle = 9i32,
        alignStart = 8i32,
        equalSize = 12i32,
        fixedHeight = 1i32,
        fixedWidth = 0i32,
        maxHeight = 5i32,
        maxWidth = 3i32,
        minHeight = 4i32,
        minWidth = 2i32,
        spacing = 13i32,
        stretchHeight = 7i32,
        stretchWidth = 6i32,
    }
}
