use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+DelegatingTypeDescriptionProvider")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "DelegatingTypeDescriptionProvider", feature = "System+ComponentModel+DelegatingTypeDescriptionProvider")]
    class DelegatingTypeDescriptionProvider: crate::System::ComponentModel::TypeDescriptionProvider {
        fields {
            pub _type: __il::Gc<crate::System::Type>,
        }
        methods {
            virtual(4) fn CreateInstance(provider: __il::Gc<crate::System::IServiceProvider>, objectType: __il::Gc<crate::System::Type>, argTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            virtual(5) fn GetCache(instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Collections::IDictionary>;
            virtual(6) fn GetExtendedTypeDescriptor(instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::ComponentModel::ICustomTypeDescriptor>;
            virtual(7) fn GetExtenderProviders(instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::ComponentModel::IExtenderProvider>>>;
            virtual(8) fn GetReflectionType(objectType: __il::Gc<crate::System::Type>, instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Type>;
            virtual(9) fn GetTypeDescriptor(objectType: __il::Gc<crate::System::Type>, instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::ComponentModel::ICustomTypeDescriptor>;
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_Provider() -> __il::Gc<crate::System::ComponentModel::TypeDescriptionProvider>;
        }
    }
}
