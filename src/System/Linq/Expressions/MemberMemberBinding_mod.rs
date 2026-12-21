use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+MemberMemberBinding")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "MemberMemberBinding", feature = "System+Linq+Expressions+MemberMemberBinding")]
    class MemberMemberBinding: crate::System::Linq::Expressions::MemberBinding {
        fields {
            pub _Bindings_k__BackingField: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::MemberBinding>>>,
        }
        methods {
            inst fn get_Bindings() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::MemberBinding>>>;
        }
    }
}
