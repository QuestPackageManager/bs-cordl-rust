use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+ReflectPropertyDescriptor")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "ReflectPropertyDescriptor", feature = "System+ComponentModel+ReflectPropertyDescriptor")]
    class ReflectPropertyDescriptor: crate::System::ComponentModel::PropertyDescriptor, fields_at = 0x84 {
        fields {
            pub state: crate::System::Collections::Specialized::BitVector32,
            pub componentClass: __il::Gc<crate::System::Type>,
            pub _cordl_type: __il::Gc<crate::System::Type>,
            pub defaultValue: __il::Gc<__il::Il2CppObject>,
            pub ambientValue: __il::Gc<__il::Il2CppObject>,
            pub propInfo: __il::Gc<crate::System::Reflection::PropertyInfo>,
            pub getMethod: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub setMethod: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub shouldSerializeMethod: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub resetMethod: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub realChangedEvent: __il::Gc<crate::System::ComponentModel::EventDescriptor>,
            pub receiverType: __il::Gc<crate::System::Type>,
        }
        methods {
            virtual(17) fn CanResetValue(component: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn ExtenderCanResetValue(provider: __il::Gc<crate::System::ComponentModel::IExtenderProvider>, component: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn ExtenderGetReceiverType() -> __il::Gc<crate::System::Type>;
            inst fn ExtenderGetType(provider: __il::Gc<crate::System::ComponentModel::IExtenderProvider>) -> __il::Gc<crate::System::Type>;
            inst fn ExtenderGetValue(provider: __il::Gc<crate::System::ComponentModel::IExtenderProvider>, component: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            inst fn ExtenderResetValue(provider: __il::Gc<crate::System::ComponentModel::IExtenderProvider>, component: __il::Gc<__il::Il2CppObject>, notifyDesc: __il::Gc<crate::System::ComponentModel::PropertyDescriptor>);
            inst fn ExtenderSetValue(provider: __il::Gc<crate::System::ComponentModel::IExtenderProvider>, component: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>, notifyDesc: __il::Gc<crate::System::ComponentModel::PropertyDescriptor>);
            inst fn ExtenderShouldSerializeValue(provider: __il::Gc<crate::System::ComponentModel::IExtenderProvider>, component: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(11) fn FillAttributes(attributes: __il::Gc<crate::System::Collections::IList>);
            virtual(18) fn GetValue(component: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New_Il2CppArray0(componentClass: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>, attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>);
            ctor fn New_PropertyInfo_MethodInfo_MethodInfo_Il2CppArray1(componentClass: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>, propInfo: __il::Gc<crate::System::Reflection::PropertyInfo>, getMethod: __il::Gc<crate::System::Reflection::MethodInfo>, setMethod: __il::Gc<crate::System::Reflection::MethodInfo>, attrs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>);
            ctor fn New_Type_MethodInfo_MethodInfo_Il2CppArray2(componentClass: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>, receiverType: __il::Gc<crate::System::Type>, getMethod: __il::Gc<crate::System::Reflection::MethodInfo>, setMethod: __il::Gc<crate::System::Reflection::MethodInfo>, attrs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>);
            virtual(19) fn OnValueChanged(component: __il::Gc<__il::Il2CppObject>, e: __il::Gc<crate::System::EventArgs>);
            virtual(20) fn ResetValue(component: __il::Gc<__il::Il2CppObject>);
            virtual(21) fn SetValue(component: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
            virtual(22) fn ShouldSerializeValue(component: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn _ctor_Il2CppArray0(componentClass: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>, attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>) = ".ctor";
            inst fn _ctor_PropertyInfo_MethodInfo_MethodInfo_Il2CppArray1(componentClass: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>, propInfo: __il::Gc<crate::System::Reflection::PropertyInfo>, getMethod: __il::Gc<crate::System::Reflection::MethodInfo>, setMethod: __il::Gc<crate::System::Reflection::MethodInfo>, attrs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>) = ".ctor";
            inst fn _ctor_Type_MethodInfo_MethodInfo_Il2CppArray2(componentClass: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>, receiverType: __il::Gc<crate::System::Type>, getMethod: __il::Gc<crate::System::Reflection::MethodInfo>, setMethod: __il::Gc<crate::System::Reflection::MethodInfo>, attrs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>) = ".ctor";
            inst fn get_AmbientValue() -> __il::Gc<__il::Il2CppObject>;
            virtual(13) fn get_ComponentType() -> __il::Gc<crate::System::Type>;
            inst fn get_DefaultValue() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_GetMethodValue() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn get_IsExtender() -> bool;
            virtual(15) fn get_IsReadOnly() -> bool;
            virtual(16) fn get_PropertyType() -> __il::Gc<crate::System::Type>;
            inst fn get_ResetMethodValue() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn get_SetMethodValue() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn get_ShouldSerializeMethodValue() -> __il::Gc<crate::System::Reflection::MethodInfo>;
        }
    }
}
