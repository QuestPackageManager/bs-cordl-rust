use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+RtFieldInfo")]
cordl_type! {
    #[il2cpp("System.Reflection", "RtFieldInfo", feature = "System+Reflection+RtFieldInfo")]
    class RtFieldInfo: crate::System::Reflection::FieldInfo, contract = RtFieldInfo_Methods {
        methods {
            abstract(34) fn CheckConsistency(target: __il::Gc<__il::Il2CppObject>);
            ctor fn New();
            abstract(32) fn UnsafeGetValue(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            abstract(33) fn UnsafeSetValue(obj: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>, invokeAttr: crate::System::Reflection::BindingFlags, binder: __il::Gc<crate::System::Reflection::Binder>, culture: __il::Gc<crate::System::Globalization::CultureInfo>);
            inst fn _ctor() = ".ctor";
        }
    }
}
