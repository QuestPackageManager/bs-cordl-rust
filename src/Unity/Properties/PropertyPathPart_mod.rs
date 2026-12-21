use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+PropertyPathPart")]
cordl_type! {
    #[il2cpp("Unity.Properties", "PropertyPathPart", feature = "Unity+Properties+PropertyPathPart")]
    struct PropertyPathPart {
        implements {
            crate::System::IEquatable_1<crate::Unity::Properties::PropertyPathPart>,
        }
        fields {
            pub m_Kind: crate::Unity::Properties::PropertyPathPartKind,
            pub m_Name: __il::Gc<__il::Il2CppString>,
            pub m_Index: i32,
            pub m_Key: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn CheckKind(_cordl_type: crate::Unity::Properties::PropertyPathPartKind);
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_PropertyPathPart0(other: crate::Unity::Properties::PropertyPathPart) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Il2CppObject2(key: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_Il2CppString0(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_i32_1(index: i32) = ".ctor";
            inst fn get_Index() -> i32;
            inst fn get_IsIndex() -> bool;
            inst fn get_IsName() -> bool;
            inst fn get_Key() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Kind() -> crate::Unity::Properties::PropertyPathPartKind;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
