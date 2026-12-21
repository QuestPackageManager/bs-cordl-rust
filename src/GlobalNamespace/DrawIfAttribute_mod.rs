use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DrawIfAttribute")]
cordl_type! {
    #[il2cpp("", "DrawIfAttribute", feature = "DrawIfAttribute")]
    class DrawIfAttribute: crate::UnityEngine::PropertyAttribute {
        fields {
            pub propertyName: __il::Gc<__il::Il2CppString>,
            pub value: __il::Gc<__il::Il2CppObject>,
            pub orValue: __il::Gc<__il::Il2CppObject>,
            pub disablingType: crate::GlobalNamespace::DrawIfAttribute_DisablingType,
        }
        types {
            #[cfg(feature = "DrawIfAttribute+DisablingType")]
            pub DisablingType = crate::GlobalNamespace::DrawIfAttribute_DisablingType;
        }
        methods {
            ctor fn New_DrawIfAttribute_DisablingType0(propertyName: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>, disablingType: crate::GlobalNamespace::DrawIfAttribute_DisablingType);
            ctor fn New_Il2CppObject_DrawIfAttribute_DisablingType1(propertyName: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>, orValue: __il::Gc<__il::Il2CppObject>, disablingType: crate::GlobalNamespace::DrawIfAttribute_DisablingType);
            inst fn _ctor_DrawIfAttribute_DisablingType0(propertyName: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>, disablingType: crate::GlobalNamespace::DrawIfAttribute_DisablingType) = ".ctor";
            inst fn _ctor_Il2CppObject_DrawIfAttribute_DisablingType1(propertyName: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>, orValue: __il::Gc<__il::Il2CppObject>, disablingType: crate::GlobalNamespace::DrawIfAttribute_DisablingType) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_DrawIfAttribute+DisablingType")]
cordl_type! {
    #[il2cpp("", "DrawIfAttribute/DisablingType")]
    enum DrawIfAttribute_DisablingType: i32 {
        DontDraw = 1i32,
        ReadOnly = 0i32,
    }
}
