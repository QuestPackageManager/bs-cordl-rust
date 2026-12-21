use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+Profiling+ProfilerFrameData_2")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Profiling", "ProfilerFrameData`2", feature = "UnityEngine+ResourceManagement+Profiling+ProfilerFrameData_2")]
    class ProfilerFrameData_2<T1, T2>: __il::Il2CppObject {
        fields {
            pub m_Data: __il::Gc<crate::System::Collections::Generic::Dictionary_2<T1, T2>>,
            pub m_Array: __il::Gc<__il::Il2CppArray<T2>>,
            pub m_Version: u32,
            pub m_ArrayVersion: u32,
        }
        methods {
            inst fn Add(key: T1, value: T2) -> bool;
            inst fn ContainsKey(key: T1) -> bool;
            inst fn Enumerate() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<T1, T2>>>;
            ctor fn New_0();
            ctor fn New_i32_1(count: i32);
            inst fn Remove(key: T1) -> bool;
            inst fn TryGetValue(key: T1, value: __il::ByRefMut<T2>) -> bool;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_1(count: i32) = ".ctor";
            inst fn get_Data() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<T1, T2>>;
            inst fn get_Item(key: T1) -> T2;
            inst fn get_Values() -> __il::Gc<__il::Il2CppArray<T2>>;
            inst fn set_Item(key: T1, value: T2);
        }
    }
}
