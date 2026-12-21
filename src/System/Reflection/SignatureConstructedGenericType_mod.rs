use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+SignatureConstructedGenericType")]
cordl_type! {
    #[il2cpp("System.Reflection", "SignatureConstructedGenericType", feature = "System+Reflection+SignatureConstructedGenericType")]
    class SignatureConstructedGenericType: crate::System::Reflection::SignatureType {
        fields {
            pub _genericTypeDefinition: __il::Gc<crate::System::Type>,
            pub _genericTypeArguments: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>,
        }
        methods {
            inst fn GetArrayRank() -> i32;
            inst fn GetGenericArguments() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>;
            inst fn GetGenericTypeDefinition() -> __il::Gc<crate::System::Type>;
            inst fn HasElementTypeImpl() -> bool;
            inst fn IsArrayImpl() -> bool;
            inst fn IsByRefImpl() -> bool;
            inst fn IsPointerImpl() -> bool;
            ctor fn New(genericTypeDefinition: __il::Gc<crate::System::Type>, typeArguments: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>);
            inst fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(genericTypeDefinition: __il::Gc<crate::System::Type>, typeArguments: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) = ".ctor";
            inst fn get_ContainsGenericParameters() -> bool;
            inst fn get_ElementType() -> __il::Gc<crate::System::Reflection::SignatureType>;
            inst fn get_GenericParameterPosition() -> i32;
            inst fn get_GenericTypeArguments() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>;
            inst fn get_IsConstructedGenericType() -> bool;
            inst fn get_IsGenericMethodParameter() -> bool;
            inst fn get_IsGenericParameter() -> bool;
            inst fn get_IsGenericTypeDefinition() -> bool;
            inst fn get_IsSZArray() -> bool;
            inst fn get_IsVariableBoundArray() -> bool;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Namespace() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
