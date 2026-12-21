use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+MemberListBinding")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "MemberListBinding", feature = "System+Linq+Expressions+MemberListBinding")]
    class MemberListBinding: crate::System::Linq::Expressions::MemberBinding {
        fields {
            pub _Initializers_k__BackingField: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::ElementInit>>>,
        }
        methods {
            inst fn get_Initializers() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::ElementInit>>>;
        }
    }
}
