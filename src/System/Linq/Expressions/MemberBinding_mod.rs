use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+MemberBinding")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "MemberBinding", feature = "System+Linq+Expressions+MemberBinding")]
    class MemberBinding: __il::Il2CppObject, contract = MemberBinding_Methods {
        fields {
            pub _BindingType_k__BackingField: crate::System::Linq::Expressions::MemberBindingType,
            pub _Member_k__BackingField: __il::Gc<crate::System::Reflection::MemberInfo>,
        }
        methods {
            inst fn get_BindingType() -> crate::System::Linq::Expressions::MemberBindingType;
            inst fn get_Member() -> __il::Gc<crate::System::Reflection::MemberInfo>;
        }
    }
}
