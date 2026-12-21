use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+ElementInit")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "ElementInit", feature = "System+Linq+Expressions+ElementInit")]
    class ElementInit: __il::Il2CppObject {
        implements {
            crate::System::Linq::Expressions::IArgumentProvider,
        }
        fields {
            pub _AddMethod_k__BackingField: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub _Arguments_k__BackingField: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>,
        }
        methods {
            inst fn GetArgument(index: i32) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn get_AddMethod() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn get_ArgumentCount() -> i32;
            inst fn get_Arguments() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>;
        }
    }
}
