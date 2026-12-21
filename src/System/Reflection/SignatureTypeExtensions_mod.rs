use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+SignatureTypeExtensions")]
cordl_type! {
    #[il2cpp("System.Reflection", "SignatureTypeExtensions", feature = "System+Reflection+SignatureTypeExtensions")]
    class SignatureTypeExtensions: __il::Il2CppObject {
        methods {
            static fn MatchesExactly(pattern: __il::Gc<crate::System::Reflection::SignatureType>, actual: __il::Gc<crate::System::Type>) -> bool;
            static fn MatchesParameterTypeExactly(pattern: __il::Gc<crate::System::Type>, parameter: __il::Gc<crate::System::Reflection::ParameterInfo>) -> bool;
            static fn TryMakeArrayType_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type> = "TryMakeArrayType";
            static fn TryMakeArrayType_i32_1(_cordl_type: __il::Gc<crate::System::Type>, rank: i32) -> __il::Gc<crate::System::Type> = "TryMakeArrayType";
            static fn TryMakeByRefType(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            static fn TryMakeGenericType(_cordl_type: __il::Gc<crate::System::Type>, instantiation: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) -> __il::Gc<crate::System::Type>;
            static fn TryMakePointerType(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            static fn TryResolve(signatureType: __il::Gc<crate::System::Reflection::SignatureType>, genericMethodParameters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) -> __il::Gc<crate::System::Type>;
            static fn TryResolveAgainstGenericMethod(signatureType: __il::Gc<crate::System::Reflection::SignatureType>, genericMethod: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Type>;
        }
    }
}
