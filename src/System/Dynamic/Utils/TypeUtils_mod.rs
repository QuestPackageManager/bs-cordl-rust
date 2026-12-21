use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Dynamic+Utils+TypeUtils")]
cordl_type! {
    #[il2cpp("System.Dynamic.Utils", "TypeUtils", feature = "System+Dynamic+Utils+TypeUtils")]
    class TypeUtils: __il::Il2CppObject {
        methods {
            static fn AreEquivalent(t1: __il::Gc<crate::System::Type>, t2: __il::Gc<crate::System::Type>) -> bool;
            static fn AreReferenceAssignable(dest: __il::Gc<crate::System::Type>, src: __il::Gc<crate::System::Type>) -> bool;
            static fn FindConversionOperator(methods: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::MethodInfo>>>, typeFrom: __il::Gc<crate::System::Type>, typeTo: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Reflection::MethodInfo>;
            static fn FindGenericType(definition: __il::Gc<crate::System::Type>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            static fn GetBooleanOperator(_cordl_type: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Reflection::MethodInfo>;
            static fn GetInvokeMethod(delegateType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Reflection::MethodInfo>;
            static fn GetNonNullableType(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            static fn GetNonRefType(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            static fn GetNullableType(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            static fn GetUserDefinedCoercionMethod(convertFrom: __il::Gc<crate::System::Type>, convertToType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Reflection::MethodInfo>;
            static fn HasArrayToInterfaceConversion(source: __il::Gc<crate::System::Type>, dest: __il::Gc<crate::System::Type>) -> bool;
            static fn HasBuiltInEqualityOperator(left: __il::Gc<crate::System::Type>, right: __il::Gc<crate::System::Type>) -> bool;
            static fn HasIdentityPrimitiveOrNullableConversionTo(source: __il::Gc<crate::System::Type>, dest: __il::Gc<crate::System::Type>) -> bool;
            static fn HasInterfaceToArrayConversion(source: __il::Gc<crate::System::Type>, dest: __il::Gc<crate::System::Type>) -> bool;
            static fn HasReferenceConversionTo(source: __il::Gc<crate::System::Type>, dest: __il::Gc<crate::System::Type>) -> bool;
            static fn HasReferenceEquality(left: __il::Gc<crate::System::Type>, right: __il::Gc<crate::System::Type>) -> bool;
            static fn IsArithmetic(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn IsBool(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn IsContravariant(t: __il::Gc<crate::System::Type>) -> bool;
            static fn IsConvertible(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn IsCovariant(t: __il::Gc<crate::System::Type>) -> bool;
            static fn IsDelegate(t: __il::Gc<crate::System::Type>) -> bool;
            static fn IsImplicitBoxingConversion(source: __il::Gc<crate::System::Type>, destination: __il::Gc<crate::System::Type>) -> bool;
            static fn IsImplicitNullableConversion(source: __il::Gc<crate::System::Type>, destination: __il::Gc<crate::System::Type>) -> bool;
            static fn IsImplicitNumericConversion(source: __il::Gc<crate::System::Type>, destination: __il::Gc<crate::System::Type>) -> bool;
            static fn IsImplicitReferenceConversion(source: __il::Gc<crate::System::Type>, destination: __il::Gc<crate::System::Type>) -> bool;
            static fn IsImplicitlyConvertibleTo(source: __il::Gc<crate::System::Type>, destination: __il::Gc<crate::System::Type>) -> bool;
            static fn IsInteger(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn IsIntegerOrBool(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn IsInvariant(t: __il::Gc<crate::System::Type>) -> bool;
            static fn IsLegalExplicitVariantDelegateConversion(source: __il::Gc<crate::System::Type>, dest: __il::Gc<crate::System::Type>) -> bool;
            static fn IsNullableOrReferenceType(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn IsNullableType(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn IsNumeric(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn IsNumericOrBool(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn IsSameOrSubclass(_cordl_type: __il::Gc<crate::System::Type>, subType: __il::Gc<crate::System::Type>) -> bool;
            static fn IsUnsignedInt(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn IsValidInstanceType(member: __il::Gc<crate::System::Reflection::MemberInfo>, instanceType: __il::Gc<crate::System::Type>) -> bool;
            static fn StrictHasReferenceConversionTo(source: __il::Gc<crate::System::Type>, dest: __il::Gc<crate::System::Type>, skipNonArray: bool) -> bool;
            static fn ValidateType_Type_Il2CppString0(_cordl_type: __il::Gc<crate::System::Type>, paramName: __il::Gc<__il::Il2CppString>) = "ValidateType";
            static fn ValidateType__cordl_bool__cordl_bool1(_cordl_type: __il::Gc<crate::System::Type>, paramName: __il::Gc<__il::Il2CppString>, allowByRef: bool, allowPointer: bool) = "ValidateType";
            static fn ValidateType_i32_2(_cordl_type: __il::Gc<crate::System::Type>, paramName: __il::Gc<__il::Il2CppString>, index: i32) -> bool = "ValidateType";
        }
    }
}
