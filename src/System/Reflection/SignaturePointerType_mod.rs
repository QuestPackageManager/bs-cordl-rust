use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+SignaturePointerType")]
cordl_type! {
    #[il2cpp("System.Reflection", "SignaturePointerType", feature = "System+Reflection+SignaturePointerType")]
    class SignaturePointerType: crate::System::Reflection::SignatureHasElementType {
        methods {
            inst fn GetArrayRank() -> i32;
            inst fn IsArrayImpl() -> bool;
            inst fn IsByRefImpl() -> bool;
            inst fn IsPointerImpl() -> bool;
            ctor fn New(elementType: __il::Gc<crate::System::Reflection::SignatureType>);
            inst fn _ctor(elementType: __il::Gc<crate::System::Reflection::SignatureType>) = ".ctor";
            inst fn get_IsSZArray() -> bool;
            inst fn get_IsVariableBoundArray() -> bool;
            inst fn get_Suffix() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
