use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+SignatureHasElementType")]
cordl_type! {
    #[il2cpp("System.Reflection", "SignatureHasElementType", feature = "System+Reflection+SignatureHasElementType")]
    class SignatureHasElementType: crate::System::Reflection::SignatureType, contract = SignatureHasElementType_Methods {
        fields {
            pub _elementType: __il::Gc<crate::System::Reflection::SignatureType>,
        }
        methods {
            abstract(47) fn GetArrayRank() -> i32;
            inst fn GetGenericArguments() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>;
            inst fn GetGenericTypeDefinition() -> __il::Gc<crate::System::Type>;
            inst fn HasElementTypeImpl() -> bool;
            abstract(32) fn IsArrayImpl() -> bool;
            abstract(34) fn IsByRefImpl() -> bool;
            abstract(36) fn IsPointerImpl() -> bool;
            ctor fn New(elementType: __il::Gc<crate::System::Reflection::SignatureType>);
            inst fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(elementType: __il::Gc<crate::System::Reflection::SignatureType>) = ".ctor";
            inst fn get_ContainsGenericParameters() -> bool;
            inst fn get_ElementType() -> __il::Gc<crate::System::Reflection::SignatureType>;
            inst fn get_GenericParameterPosition() -> i32;
            inst fn get_GenericTypeArguments() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>;
            inst fn get_IsConstructedGenericType() -> bool;
            inst fn get_IsGenericMethodParameter() -> bool;
            inst fn get_IsGenericParameter() -> bool;
            inst fn get_IsGenericTypeDefinition() -> bool;
            abstract(42) fn get_IsSZArray() -> bool;
            abstract(43) fn get_IsVariableBoundArray() -> bool;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Namespace() -> __il::Gc<__il::Il2CppString>;
            abstract(138) fn get_Suffix() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
