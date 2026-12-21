use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+TypeConverter_2")]
cordl_type! {
    #[il2cpp("Unity.Properties", "TypeConverter`2", feature = "Unity+Properties+TypeConverter_2")]
    class TypeConverter_2<TSource, TDestination>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(value: __il::ByRefMut<TSource>) -> TDestination;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
