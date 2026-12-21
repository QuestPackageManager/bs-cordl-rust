use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+ScriptingRuntimeHelpers")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "ScriptingRuntimeHelpers", feature = "System+Linq+Expressions+Interpreter+ScriptingRuntimeHelpers")]
    class ScriptingRuntimeHelpers: __il::Il2CppObject {
        methods {
            static fn GetPrimitiveDefaultValue(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            static fn Int32ToObject(i: i32) -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
