use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+CustomAttributeTypedArgument")]
cordl_type! {
    #[il2cpp("System.Reflection", "CustomAttributeTypedArgument", feature = "System+Reflection+CustomAttributeTypedArgument")]
    struct CustomAttributeTypedArgument {
        fields {
            pub _ArgumentType_k__BackingField: __il::Gc<crate::System::Type>,
            pub _Value_k__BackingField: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            static fn CanonicalizeValue(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString__cordl_bool1(typed: bool) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_Type_Il2CppObject1(argumentType: __il::Gc<crate::System::Type>, value: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_ArgumentType() -> __il::Gc<crate::System::Type>;
            inst fn get_Value() -> __il::Gc<__il::Il2CppObject>;
            static fn op_Equality(left: crate::System::Reflection::CustomAttributeTypedArgument, right: crate::System::Reflection::CustomAttributeTypedArgument) -> bool;
            static fn op_Inequality(left: crate::System::Reflection::CustomAttributeTypedArgument, right: crate::System::Reflection::CustomAttributeTypedArgument) -> bool;
        }
    }
}
