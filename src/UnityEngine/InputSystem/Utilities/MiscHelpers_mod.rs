use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+MiscHelpers")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "MiscHelpers", feature = "UnityEngine+InputSystem+Utilities+MiscHelpers")]
    class MiscHelpers: __il::Il2CppObject {
        methods {
            static fn EveryNth<TValue>(enumerable: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TValue>>, n: i32, start: i32) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TValue>>;
            static fn GetValueOrDefault<TKey, TValue>(dictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, TValue>>, key: TKey) -> TValue;
            static fn IndexOf<TValue>(enumerable: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TValue>>, value: TValue) -> i32;
        }
    }
}
