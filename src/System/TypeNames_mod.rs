use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+TypeNames")]
cordl_type! {
    #[il2cpp("System", "TypeNames", feature = "System+TypeNames")]
    class TypeNames: __il::Il2CppObject {
        types {
            #[cfg(feature = "System+TypeNames+ATypeName")]
            pub ATypeName = crate::System::TypeNames_ATypeName;
        }
    }
}
#[cfg(feature = "cordl_class_System+TypeNames+ATypeName")]
cordl_type! {
    #[il2cpp("System", "TypeNames/ATypeName", feature = "System+TypeNames+ATypeName")]
    class TypeNames_ATypeName: __il::Il2CppObject, contract = TypeNames_ATypeName_Methods {
        implements {
            crate::System::IEquatable_1<__il::Gc<crate::System::TypeName>>,
            crate::System::TypeName,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(other: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_TypeName0(other: __il::Gc<crate::System::TypeName>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            abstract(6) fn get_DisplayName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
