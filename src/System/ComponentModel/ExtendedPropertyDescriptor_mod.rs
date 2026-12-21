use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+ExtendedPropertyDescriptor")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "ExtendedPropertyDescriptor", feature = "System+ComponentModel+ExtendedPropertyDescriptor")]
    class ExtendedPropertyDescriptor: crate::System::ComponentModel::PropertyDescriptor {
        fields {
            pub _extenderInfo: __il::Gc<crate::System::ComponentModel::ReflectPropertyDescriptor>,
            pub _provider: __il::Gc<crate::System::ComponentModel::IExtenderProvider>,
        }
        methods {
            virtual(17) fn CanResetValue(comp: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(18) fn GetValue(comp: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(extenderInfo: __il::Gc<crate::System::ComponentModel::ReflectPropertyDescriptor>, receiverType: __il::Gc<crate::System::Type>, provider: __il::Gc<crate::System::ComponentModel::IExtenderProvider>, attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>);
            virtual(20) fn ResetValue(comp: __il::Gc<__il::Il2CppObject>);
            virtual(21) fn SetValue(component: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
            virtual(22) fn ShouldSerializeValue(comp: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn _ctor(extenderInfo: __il::Gc<crate::System::ComponentModel::ReflectPropertyDescriptor>, receiverType: __il::Gc<crate::System::Type>, provider: __il::Gc<crate::System::ComponentModel::IExtenderProvider>, attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>) = ".ctor";
            virtual(13) fn get_ComponentType() -> __il::Gc<crate::System::Type>;
            virtual(9) fn get_DisplayName() -> __il::Gc<__il::Il2CppString>;
            virtual(15) fn get_IsReadOnly() -> bool;
            virtual(16) fn get_PropertyType() -> __il::Gc<crate::System::Type>;
        }
    }
}
