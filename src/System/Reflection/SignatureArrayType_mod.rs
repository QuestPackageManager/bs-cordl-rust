use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+SignatureArrayType")]
cordl_type! {
    #[il2cpp("System.Reflection", "SignatureArrayType", feature = "System+Reflection+SignatureArrayType")]
    class SignatureArrayType: crate::System::Reflection::SignatureHasElementType {
        fields {
            pub _rank: i32,
            pub _isMultiDim: bool,
        }
        methods {
            inst fn GetArrayRank() -> i32;
            inst fn IsArrayImpl() -> bool;
            inst fn IsByRefImpl() -> bool;
            inst fn IsPointerImpl() -> bool;
            ctor fn New(elementType: __il::Gc<crate::System::Reflection::SignatureType>, rank: i32, isMultiDim: bool);
            inst fn _ctor(elementType: __il::Gc<crate::System::Reflection::SignatureType>, rank: i32, isMultiDim: bool) = ".ctor";
            inst fn get_IsSZArray() -> bool;
            inst fn get_IsVariableBoundArray() -> bool;
            inst fn get_Suffix() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
