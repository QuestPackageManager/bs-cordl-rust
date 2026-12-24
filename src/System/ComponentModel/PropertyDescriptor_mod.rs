use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+PropertyDescriptor")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "PropertyDescriptor", feature = "System+ComponentModel+PropertyDescriptor")]
    class PropertyDescriptor: crate::System::ComponentModel::MemberDescriptor, contract = PropertyDescriptor_Methods {
        fields {
            pub _converter: __il::Gc<crate::System::ComponentModel::TypeConverter>,
            pub _valueChangedHandlers: __il::Gc<crate::System::Collections::Hashtable>,
            pub _editors: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub _editorTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>,
            pub _editorCount: i32,
        }
        methods {
            abstract(17) fn CanResetValue(component: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn CreateInstance(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(11) fn FillAttributes(attributeList: __il::Gc<crate::System::Collections::IList>);
            virtual(2) fn GetHashCode() -> i32;
            virtual(12) fn GetInvocationTarget(_cordl_type: __il::Gc<crate::System::Type>, instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetTypeFromName(typeName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Type>;
            abstract(18) fn GetValue(component: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New_Il2CppString0(name: __il::Gc<__il::Il2CppString>, attrs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>);
            ctor fn New_MemberDescriptor1(descr: __il::Gc<crate::System::ComponentModel::MemberDescriptor>, attrs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>);
            virtual(19) fn OnValueChanged(component: __il::Gc<__il::Il2CppObject>, e: __il::Gc<crate::System::EventArgs>);
            abstract(20) fn ResetValue(component: __il::Gc<__il::Il2CppObject>);
            abstract(21) fn SetValue(component: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
            abstract(22) fn ShouldSerializeValue(component: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn _ctor_Il2CppString0(name: __il::Gc<__il::Il2CppString>, attrs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>) = ".ctor";
            inst fn _ctor_MemberDescriptor1(descr: __il::Gc<crate::System::ComponentModel::MemberDescriptor>, attrs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>) = ".ctor";
            abstract(13) fn get_ComponentType() -> __il::Gc<crate::System::Type>;
            virtual(14) fn get_Converter() -> __il::Gc<crate::System::ComponentModel::TypeConverter>;
            abstract(15) fn get_IsReadOnly() -> bool;
            abstract(16) fn get_PropertyType() -> __il::Gc<crate::System::Type>;
        }
    }
}
