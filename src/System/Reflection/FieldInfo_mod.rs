use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+FieldInfo")]
cordl_type! {
    #[il2cpp("System.Reflection", "FieldInfo", feature = "System+Reflection+FieldInfo")]
    class FieldInfo: crate::System::Reflection::MemberInfo, contract = FieldInfo_Methods {
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn GetFieldFromHandle_RuntimeFieldHandle0(handle: crate::System::RuntimeFieldHandle) -> __il::Gc<crate::System::Reflection::FieldInfo> = "GetFieldFromHandle";
            static fn GetFieldFromHandle_RuntimeTypeHandle1(handle: crate::System::RuntimeFieldHandle, declaringType: crate::System::RuntimeTypeHandle) -> __il::Gc<crate::System::Reflection::FieldInfo> = "GetFieldFromHandle";
            virtual(31) fn GetFieldOffset() -> i32;
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetPseudoCustomAttributes() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            inst fn GetPseudoCustomAttributesData() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::CustomAttributeData>>>;
            virtual(30) fn GetRawConstantValue() -> __il::Gc<__il::Il2CppObject>;
            abstract(26) fn GetValue(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New();
            virtual(29) fn SetValueDirect(obj: crate::System::TypedReference, value: __il::Gc<__il::Il2CppObject>);
            abstract(28) fn SetValue_BindingFlags_Binder_CultureInfo1(obj: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>, invokeAttr: crate::System::Reflection::BindingFlags, binder: __il::Gc<crate::System::Reflection::Binder>, culture: __il::Gc<crate::System::Globalization::CultureInfo>) = "SetValue";
            inst fn SetValue_Il2CppObject_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>) = "SetValue";
            inst fn _ctor() = ".ctor";
            abstract(16) fn get_Attributes() -> crate::System::Reflection::FieldAttributes;
            abstract(25) fn get_FieldHandle() -> crate::System::RuntimeFieldHandle;
            abstract(17) fn get_FieldType() -> __il::Gc<crate::System::Type>;
            inst fn get_IsFamily() -> bool;
            inst fn get_IsInitOnly() -> bool;
            inst fn get_IsLiteral() -> bool;
            inst fn get_IsNotSerialized() -> bool;
            inst fn get_IsPrivate() -> bool;
            inst fn get_IsPublic() -> bool;
            inst fn get_IsStatic() -> bool;
            virtual(7) fn get_MemberType() -> crate::System::Reflection::MemberTypes;
            inst fn get_marshal_info() -> __il::Gc<crate::System::Runtime::InteropServices::MarshalAsAttribute>;
            static fn internal_from_handle_type(field_handle: crate::System::IntPtr, type_handle: crate::System::IntPtr) -> __il::Gc<crate::System::Reflection::FieldInfo>;
            static fn op_Equality(left: __il::Gc<crate::System::Reflection::FieldInfo>, right: __il::Gc<crate::System::Reflection::FieldInfo>) -> bool;
            static fn op_Inequality(left: __il::Gc<crate::System::Reflection::FieldInfo>, right: __il::Gc<crate::System::Reflection::FieldInfo>) -> bool;
        }
    }
}
