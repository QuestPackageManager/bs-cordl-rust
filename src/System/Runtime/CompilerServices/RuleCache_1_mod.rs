use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+RuleCache_1")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "RuleCache`1", feature = "System+Runtime+CompilerServices+RuleCache_1")]
    class RuleCache_1<T>: __il::Il2CppObject {
        fields {
            pub _rules: __il::Gc<__il::Il2CppArray<T>>,
            pub _cacheLock: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            static fn AddOrInsert(rules: __il::Gc<__il::Il2CppArray<T>>, item: T) -> __il::Gc<__il::Il2CppArray<T>>;
            inst fn AddRule(newRule: T);
            inst fn GetRules() -> __il::Gc<__il::Il2CppArray<T>>;
            inst fn MoveRule(rule: T, i: i32);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
