use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+SwitchCase")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "SwitchCase", feature = "System+Linq+Expressions+SwitchCase")]
    class SwitchCase: __il::Il2CppObject {
        fields {
            pub _TestValues_k__BackingField: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>,
            pub _Body_k__BackingField: __il::Gc<crate::System::Linq::Expressions::Expression>,
        }
        methods {
            inst fn get_Body() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn get_TestValues() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>;
        }
    }
}
