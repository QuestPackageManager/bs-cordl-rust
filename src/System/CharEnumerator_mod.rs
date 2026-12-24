use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+CharEnumerator")]
cordl_type! {
    #[il2cpp("System", "CharEnumerator", feature = "System+CharEnumerator")]
    class CharEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<__il::Il2CppChar>,
            crate::System::Collections::IEnumerator,
            crate::System::ICloneable,
            crate::System::IDisposable,
        }
        fields {
            pub _str: __il::Gc<__il::Il2CppString>,
            pub _index: i32,
            pub _currentElement: __il::Il2CppChar,
        }
        methods {
            inst fn Clone() -> __il::Gc<__il::Il2CppObject>;
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            ctor fn New_1();
            ctor fn New_Il2CppString0(str: __il::Gc<__il::Il2CppString>);
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_Il2CppString0(str: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Current() -> __il::Il2CppChar;
        }
    }
}
