use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+MemberAssignment")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "MemberAssignment", feature = "System+Linq+Expressions+MemberAssignment")]
    class MemberAssignment: crate::System::Linq::Expressions::MemberBinding {
        fields {
            pub _expression: __il::Gc<crate::System::Linq::Expressions::Expression>,
        }
        methods {
            inst fn get_Expression() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
        }
    }
}
