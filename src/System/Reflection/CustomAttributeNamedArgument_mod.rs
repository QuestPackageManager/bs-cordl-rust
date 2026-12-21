use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+CustomAttributeNamedArgument")]
cordl_type! {
    #[il2cpp("System.Reflection", "CustomAttributeNamedArgument", feature = "System+Reflection+CustomAttributeNamedArgument")]
    struct CustomAttributeNamedArgument {
        fields {
            pub _TypedValue_k__BackingField: crate::System::Reflection::CustomAttributeTypedArgument,
            pub _IsField_k__BackingField: bool,
            pub _MemberName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _attributeType: __il::Gc<crate::System::Type>,
            pub _lazyMemberInfo: __il::Gc<crate::System::Reflection::MemberInfo>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_MemberInfo_CustomAttributeTypedArgument2(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, typedArgument: crate::System::Reflection::CustomAttributeTypedArgument) = ".ctor";
            inst fn _ctor_MemberInfo_Il2CppObject1(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, value: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_Type_Il2CppString__cordl_bool_CustomAttributeTypedArgument0(attributeType: __il::Gc<crate::System::Type>, memberName: __il::Gc<__il::Il2CppString>, isField: bool, typedValue: crate::System::Reflection::CustomAttributeTypedArgument) = ".ctor";
            inst fn get_IsField() -> bool;
            inst fn get_MemberInfo() -> __il::Gc<crate::System::Reflection::MemberInfo>;
            inst fn get_MemberName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_TypedValue() -> crate::System::Reflection::CustomAttributeTypedArgument;
            static fn op_Equality(left: crate::System::Reflection::CustomAttributeNamedArgument, right: crate::System::Reflection::CustomAttributeNamedArgument) -> bool;
            static fn op_Inequality(left: crate::System::Reflection::CustomAttributeNamedArgument, right: crate::System::Reflection::CustomAttributeNamedArgument) -> bool;
        }
    }
}
