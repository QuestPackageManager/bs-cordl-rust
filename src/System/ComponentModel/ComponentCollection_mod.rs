use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+ComponentCollection")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "ComponentCollection", feature = "System+ComponentModel+ComponentCollection")]
    class ComponentCollection: crate::System::Collections::ReadOnlyCollectionBase {
        methods {
            virtual(11) fn get_Item(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::ComponentModel::IComponent>;
        }
    }
}
