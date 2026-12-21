use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+ArgInfo")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "ArgInfo", feature = "System+Runtime+Remoting+Messaging+ArgInfo")]
    class ArgInfo: __il::Il2CppObject {
        fields {
            pub _paramMap: __il::Gc<__il::Il2CppArray<i32>>,
            pub _inoutArgCount: i32,
            pub _method: __il::Gc<crate::System::Reflection::MethodBase>,
        }
        methods {
            inst fn GetInOutArgs(args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            ctor fn New(method: __il::Gc<crate::System::Reflection::MethodBase>, _cordl_type: crate::System::Runtime::Remoting::Messaging::ArgInfoType);
            inst fn _ctor(method: __il::Gc<crate::System::Reflection::MethodBase>, _cordl_type: crate::System::Runtime::Remoting::Messaging::ArgInfoType) = ".ctor";
        }
    }
}
