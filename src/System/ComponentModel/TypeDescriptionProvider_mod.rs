use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+TypeDescriptionProvider")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "TypeDescriptionProvider", feature = "System+ComponentModel+TypeDescriptionProvider")]
    class TypeDescriptionProvider: __il::Il2CppObject, contract = TypeDescriptionProvider_Methods {
        fields {
            pub _parent: __il::Gc<crate::System::ComponentModel::TypeDescriptionProvider>,
            pub _emptyDescriptor: __il::Gc<crate::System::ComponentModel::TypeDescriptionProvider_EmptyCustomTypeDescriptor>,
        }
        types {
            #[cfg(feature = "System+ComponentModel+TypeDescriptionProvider+EmptyCustomTypeDescriptor")]
            pub EmptyCustomTypeDescriptor = crate::System::ComponentModel::TypeDescriptionProvider_EmptyCustomTypeDescriptor;
        }
        methods {
            virtual(4) fn CreateInstance(provider: __il::Gc<crate::System::IServiceProvider>, objectType: __il::Gc<crate::System::Type>, argTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            virtual(5) fn GetCache(instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Collections::IDictionary>;
            virtual(6) fn GetExtendedTypeDescriptor(instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::ComponentModel::ICustomTypeDescriptor>;
            virtual(7) fn GetExtenderProviders(instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::ComponentModel::IExtenderProvider>>>;
            virtual(8) fn GetReflectionType_Il2CppObject1(objectType: __il::Gc<crate::System::Type>, instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Type> = "GetReflectionType";
            inst fn GetReflectionType_Type0(objectType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type> = "GetReflectionType";
            inst fn GetTypeDescriptor_Il2CppObject1(instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::ComponentModel::ICustomTypeDescriptor> = "GetTypeDescriptor";
            inst fn GetTypeDescriptor_Type0(objectType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::ComponentModel::ICustomTypeDescriptor> = "GetTypeDescriptor";
            virtual(9) fn GetTypeDescriptor_Type_Il2CppObject2(objectType: __il::Gc<crate::System::Type>, instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::ComponentModel::ICustomTypeDescriptor> = "GetTypeDescriptor";
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_System+ComponentModel+TypeDescriptionProvider+EmptyCustomTypeDescriptor"
)]
cordl_type! {
    #[il2cpp("System.ComponentModel", "TypeDescriptionProvider/EmptyCustomTypeDescriptor", feature = "System+ComponentModel+TypeDescriptionProvider+EmptyCustomTypeDescriptor")]
    class TypeDescriptionProvider_EmptyCustomTypeDescriptor: crate::System::ComponentModel::CustomTypeDescriptor {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
