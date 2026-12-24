use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+ValueStringBuilder")]
cordl_type! {
    #[il2cpp("System.Text", "ValueStringBuilder", feature = "System+Text+ValueStringBuilder")]
    struct ValueStringBuilder {
        fields {
            pub _arrayToReturnToPool: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub _chars: crate::System::Span_1<__il::Il2CppChar>,
            pub _pos: i32,
        }
        methods {
            inst fn AppendSlow(s: __il::Gc<__il::Il2CppString>);
            inst fn AppendSpan(length: i32) -> crate::System::Span_1<__il::Il2CppChar>;
            inst fn Append_Il2CppChar0(c: __il::Il2CppChar) = "Append";
            inst fn Append_Il2CppChar_i32_2(c: __il::Il2CppChar, count: i32) = "Append";
            inst fn Append_Il2CppObject_i32_3(value: __il::Gc<__il::Il2CppObject>, length: i32) = "Append";
            inst fn Append_Il2CppString1(s: __il::Gc<__il::Il2CppString>) = "Append";
            inst fn Dispose();
            inst fn Grow(requiredAdditionalCapacity: i32);
            inst fn GrowAndAppend(c: __il::Il2CppChar);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn TryCopyTo(destination: crate::System::Span_1<__il::Il2CppChar>, charsWritten: __il::ByRefMut<i32>) -> bool;
            inst fn _ctor(initialBuffer: crate::System::Span_1<__il::Il2CppChar>) = ".ctor";
            inst fn get_Item(index: i32) -> __il::Il2CppChar as __il::ByRefMut<__il::Il2CppChar>;
            inst fn get_Length() -> i32;
        }
    }
}
