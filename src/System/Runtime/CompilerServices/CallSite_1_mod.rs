use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+CallSite_1")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "CallSite`1", feature = "System+Runtime+CompilerServices+CallSite_1")]
    class CallSite_1<T>: crate::System::Runtime::CompilerServices::CallSite, fields_at = 0x19 {
        fields {
            pub Target: T,
            pub Rules: __il::Gc<__il::Il2CppArray<T>>,
        }
        methods {
            inst fn AddRule(newRule: T);
            static fn Convert(arg: __il::Gc<crate::System::Linq::Expressions::Expression>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            static fn Create(binder: __il::Gc<crate::System::Runtime::CompilerServices::CallSiteBinder>) -> __il::Gc<crate::System::Runtime::CompilerServices::CallSite_1<T>>;
            inst fn CreateCustomNoMatchDelegate(invoke: __il::Gc<crate::System::Reflection::MethodInfo>) -> T;
            inst fn CreateCustomUpdateDelegate(invoke: __il::Gc<crate::System::Reflection::MethodInfo>) -> T;
            inst fn CreateMatchMaker() -> __il::Gc<crate::System::Runtime::CompilerServices::CallSite_1<T>>;
            inst fn GetUpdateDelegate_0() -> T = "GetUpdateDelegate";
            inst fn GetUpdateDelegate_ByRefMut1(addr: __il::ByRefMut<T>) -> T = "GetUpdateDelegate";
            inst fn MakeUpdateDelegate() -> T;
            inst fn MoveRule(i: i32);
            ctor fn New_1();
            ctor fn New_CallSiteBinder0(binder: __il::Gc<crate::System::Runtime::CompilerServices::CallSiteBinder>);
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_CallSiteBinder0(binder: __il::Gc<crate::System::Runtime::CompilerServices::CallSiteBinder>) = ".ctor";
            inst fn get_Update() -> T;
        }
    }
}
