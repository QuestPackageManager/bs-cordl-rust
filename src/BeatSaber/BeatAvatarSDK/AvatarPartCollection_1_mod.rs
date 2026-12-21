use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+BeatAvatarSDK+AvatarPartCollection_1")]
cordl_type! {
    #[il2cpp("BeatSaber.BeatAvatarSDK", "AvatarPartCollection`1", feature = "BeatSaber+BeatAvatarSDK+AvatarPartCollection_1")]
    class AvatarPartCollection_1<T>: __il::Il2CppObject {
        fields {
            pub _partById: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, T>>,
            pub _partIndexById: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, i32>>,
            pub _parts: __il::Gc<__il::Il2CppArray<T>>,
        }
        methods {
            inst fn GetById(id: __il::Gc<__il::Il2CppString>) -> T;
            inst fn GetByIndex(index: i32) -> T;
            inst fn GetDefault() -> T;
            inst fn GetIndexById(id: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn GetRandom() -> T;
            ctor fn New(parts: __il::Gc<__il::Il2CppArray<T>>);
            inst fn _ctor(parts: __il::Gc<__il::Il2CppArray<T>>) = ".ctor";
            inst fn get_count() -> i32;
            inst fn get_parts() -> __il::Gc<__il::Il2CppArray<T>>;
        }
    }
}
