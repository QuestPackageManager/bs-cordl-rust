use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+Emit+TypeBuilder")]
cordl_type! {
    #[il2cpp("System.Reflection.Emit", "TypeBuilder", feature = "System+Reflection+Emit+TypeBuilder")]
    class TypeBuilder: crate::System::Reflection::TypeInfo {
        consts {
            UnspecifiedTypeSize: i32 = 0i32;
        }
        methods {
            virtual(55) fn GetAttributeFlagsImpl() -> crate::System::Reflection::TypeAttributes;
            virtual(81) fn GetConstructorImpl(bindingAttr: crate::System::Reflection::BindingFlags, binder: __il::Gc<crate::System::Reflection::Binder>, callConvention: crate::System::Reflection::CallingConventions, types: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, modifiers: __il::Gc<__il::Il2CppArray<crate::System::Reflection::ParameterModifier>>) -> __il::Gc<crate::System::Reflection::ConstructorInfo>;
            virtual(83) fn GetConstructors(bindingAttr: crate::System::Reflection::BindingFlags) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ConstructorInfo>>>;
            virtual(14) fn GetCustomAttributes_Type__cordl_bool1(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            virtual(13) fn GetCustomAttributes__cordl_bool0(inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            virtual(46) fn GetElementType() -> __il::Gc<crate::System::Type>;
            virtual(85) fn GetEvent(name: __il::Gc<__il::Il2CppString>, bindingAttr: crate::System::Reflection::BindingFlags) -> __il::Gc<crate::System::Reflection::EventInfo>;
            virtual(86) fn GetEvents(bindingAttr: crate::System::Reflection::BindingFlags) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::EventInfo>>>;
            virtual(88) fn GetField(name: __il::Gc<__il::Il2CppString>, bindingAttr: crate::System::Reflection::BindingFlags) -> __il::Gc<crate::System::Reflection::FieldInfo>;
            virtual(90) fn GetFields(bindingAttr: crate::System::Reflection::BindingFlags) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::FieldInfo>>>;
            virtual(120) fn GetInterface(name: __il::Gc<__il::Il2CppString>, ignoreCase: bool) -> __il::Gc<crate::System::Type>;
            virtual(121) fn GetInterfaces() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>;
            virtual(94) fn GetMembers(bindingAttr: crate::System::Reflection::BindingFlags) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::MemberInfo>>>;
            virtual(101) fn GetMethodImpl(name: __il::Gc<__il::Il2CppString>, bindingAttr: crate::System::Reflection::BindingFlags, binder: __il::Gc<crate::System::Reflection::Binder>, callConvention: crate::System::Reflection::CallingConventions, types: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, modifiers: __il::Gc<__il::Il2CppArray<crate::System::Reflection::ParameterModifier>>) -> __il::Gc<crate::System::Reflection::MethodInfo>;
            virtual(103) fn GetMethods(bindingAttr: crate::System::Reflection::BindingFlags) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::MethodInfo>>>;
            virtual(104) fn GetNestedType(name: __il::Gc<__il::Il2CppString>, bindingAttr: crate::System::Reflection::BindingFlags) -> __il::Gc<crate::System::Type>;
            virtual(113) fn GetProperties(bindingAttr: crate::System::Reflection::BindingFlags) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::PropertyInfo>>>;
            virtual(111) fn GetPropertyImpl(name: __il::Gc<__il::Il2CppString>, bindingAttr: crate::System::Reflection::BindingFlags, binder: __il::Gc<crate::System::Reflection::Binder>, returnType: __il::Gc<crate::System::Type>, types: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, modifiers: __il::Gc<__il::Il2CppArray<crate::System::Reflection::ParameterModifier>>) -> __il::Gc<crate::System::Reflection::PropertyInfo>;
            virtual(45) fn HasElementTypeImpl() -> bool;
            virtual(118) fn InvokeMember(name: __il::Gc<__il::Il2CppString>, invokeAttr: crate::System::Reflection::BindingFlags, binder: __il::Gc<crate::System::Reflection::Binder>, target: __il::Gc<__il::Il2CppObject>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, modifiers: __il::Gc<__il::Il2CppArray<crate::System::Reflection::ParameterModifier>>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, namedParameters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<__il::Il2CppObject>;
            virtual(32) fn IsArrayImpl() -> bool;
            virtual(34) fn IsByRefImpl() -> bool;
            virtual(66) fn IsCOMObjectImpl() -> bool;
            virtual(12) fn IsDefined(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> bool;
            virtual(36) fn IsPointerImpl() -> bool;
            virtual(74) fn IsPrimitiveImpl() -> bool;
            virtual(27) fn get_Assembly() -> __il::Gc<crate::System::Reflection::Assembly>;
            virtual(25) fn get_AssemblyQualifiedName() -> __il::Gc<__il::Il2CppString>;
            virtual(117) fn get_BaseType() -> __il::Gc<crate::System::Type>;
            virtual(26) fn get_FullName() -> __il::Gc<__il::Il2CppString>;
            virtual(116) fn get_GUID() -> crate::System::Guid;
            virtual(28) fn get_Module() -> __il::Gc<crate::System::Reflection::Module>;
            virtual(8) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(24) fn get_Namespace() -> __il::Gc<__il::Il2CppString>;
            virtual(30) fn get_UnderlyingSystemType() -> __il::Gc<crate::System::Type>;
        }
    }
}
