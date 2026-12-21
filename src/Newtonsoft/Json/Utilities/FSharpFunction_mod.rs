use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+FSharpFunction")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "FSharpFunction", feature = "Newtonsoft+Json+Utilities+FSharpFunction")]
    class FSharpFunction: __il::Il2CppObject {
        fields {
            pub _instance: __il::Gc<__il::Il2CppObject>,
            pub _invoker: __il::Gc<crate::Newtonsoft::Json::Utilities::MethodCall_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>,
        }
        methods {
            inst fn Invoke(args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(instance: __il::Gc<__il::Il2CppObject>, invoker: __il::Gc<crate::Newtonsoft::Json::Utilities::MethodCall_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>);
            inst fn _ctor(instance: __il::Gc<__il::Il2CppObject>, invoker: __il::Gc<crate::Newtonsoft::Json::Utilities::MethodCall_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>) = ".ctor";
        }
    }
}
