use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+CallSiteOps")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "CallSiteOps", feature = "System+Runtime+CompilerServices+CallSiteOps")]
    class CallSiteOps: __il::Il2CppObject {
        methods {
            static fn AddRule<T>(site: __il::Gc<crate::System::Runtime::CompilerServices::CallSite_1<T>>, rule: T);
            static fn Bind<T>(binder: __il::Gc<crate::System::Runtime::CompilerServices::CallSiteBinder>, site: __il::Gc<crate::System::Runtime::CompilerServices::CallSite_1<T>>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> T;
            static fn ClearMatch(site: __il::Gc<crate::System::Runtime::CompilerServices::CallSite>);
            static fn CreateMatchmaker<T>(site: __il::Gc<crate::System::Runtime::CompilerServices::CallSite_1<T>>) -> __il::Gc<crate::System::Runtime::CompilerServices::CallSite_1<T>>;
            static fn GetCachedRules<T>(cache: __il::Gc<crate::System::Runtime::CompilerServices::RuleCache_1<T>>) -> __il::Gc<__il::Il2CppArray<T>>;
            static fn GetMatch(site: __il::Gc<crate::System::Runtime::CompilerServices::CallSite>) -> bool;
            static fn GetRuleCache<T>(site: __il::Gc<crate::System::Runtime::CompilerServices::CallSite_1<T>>) -> __il::Gc<crate::System::Runtime::CompilerServices::RuleCache_1<T>>;
            static fn GetRules<T>(site: __il::Gc<crate::System::Runtime::CompilerServices::CallSite_1<T>>) -> __il::Gc<__il::Il2CppArray<T>>;
            static fn MoveRule<T>(cache: __il::Gc<crate::System::Runtime::CompilerServices::RuleCache_1<T>>, rule: T, i: i32);
            static fn SetNotMatched(site: __il::Gc<crate::System::Runtime::CompilerServices::CallSite>) -> bool;
            static fn UpdateRules<T>(_cordl_this: __il::Gc<crate::System::Runtime::CompilerServices::CallSite_1<T>>, matched: i32);
        }
    }
}
