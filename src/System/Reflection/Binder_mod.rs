use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+Binder")]
cordl_type! {
    #[il2cpp("System.Reflection", "Binder", feature = "System+Reflection+Binder")]
    class Binder: __il::Il2CppObject, contract = Binder_Methods {
        methods {
            abstract(4) fn BindToField(bindingAttr: crate::System::Reflection::BindingFlags, _cordl_match: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::FieldInfo>>>, value: __il::Gc<__il::Il2CppObject>, culture: __il::Gc<crate::System::Globalization::CultureInfo>) -> __il::Gc<crate::System::Reflection::FieldInfo>;
            abstract(5) fn BindToMethod(bindingAttr: crate::System::Reflection::BindingFlags, _cordl_match: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::MethodBase>>>, args: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>>, modifiers: __il::Gc<__il::Il2CppArray<crate::System::Reflection::ParameterModifier>>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, names: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, state: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> __il::Gc<crate::System::Reflection::MethodBase>;
            abstract(6) fn ChangeType(value: __il::Gc<__il::Il2CppObject>, _cordl_type: __il::Gc<crate::System::Type>, culture: __il::Gc<crate::System::Globalization::CultureInfo>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New();
            abstract(7) fn ReorderArgumentArray(args: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>>, state: __il::Gc<__il::Il2CppObject>);
            abstract(8) fn SelectMethod(bindingAttr: crate::System::Reflection::BindingFlags, _cordl_match: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::MethodBase>>>, types: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, modifiers: __il::Gc<__il::Il2CppArray<crate::System::Reflection::ParameterModifier>>) -> __il::Gc<crate::System::Reflection::MethodBase>;
            abstract(9) fn SelectProperty(bindingAttr: crate::System::Reflection::BindingFlags, _cordl_match: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::PropertyInfo>>>, returnType: __il::Gc<crate::System::Type>, indexes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, modifiers: __il::Gc<__il::Il2CppArray<crate::System::Reflection::ParameterModifier>>) -> __il::Gc<crate::System::Reflection::PropertyInfo>;
            inst fn _ctor() = ".ctor";
        }
    }
}
