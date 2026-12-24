use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+ConstructorInfo")]
cordl_type! {
    #[il2cpp("System.Reflection", "ConstructorInfo", feature = "System+Reflection+ConstructorInfo")]
    class ConstructorInfo: crate::System::Reflection::MethodBase, contract = ConstructorInfo_Methods {
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            abstract(41) fn Invoke_BindingFlags_Binder_Il2CppArray_CultureInfo1(invokeAttr: crate::System::Reflection::BindingFlags, binder: __il::Gc<crate::System::Reflection::Binder>, parameters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, culture: __il::Gc<crate::System::Globalization::CultureInfo>) -> __il::Gc<__il::Il2CppObject> = "Invoke";
            inst fn Invoke_Il2CppArray0(parameters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject> = "Invoke";
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(7) fn get_MemberType() -> crate::System::Reflection::MemberTypes;
            static fn op_Equality(left: __il::Gc<crate::System::Reflection::ConstructorInfo>, right: __il::Gc<crate::System::Reflection::ConstructorInfo>) -> bool;
            static fn op_Inequality(left: __il::Gc<crate::System::Reflection::ConstructorInfo>, right: __il::Gc<crate::System::Reflection::ConstructorInfo>) -> bool;
        }
    }
}
