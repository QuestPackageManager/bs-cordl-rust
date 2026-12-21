use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+GameObjectCreationParameters")]
cordl_type! {
    #[il2cpp("Zenject", "GameObjectCreationParameters", feature = "Zenject+GameObjectCreationParameters")]
    class GameObjectCreationParameters: __il::Il2CppObject {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _GroupName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _ParentTransform_k__BackingField: __il::Gc<crate::UnityEngine::Transform>,
            pub _ParentTransformGetter_k__BackingField: __il::Gc<crate::System::Func_2<__il::Gc<crate::Zenject::InjectContext>, __il::Gc<crate::UnityEngine::Transform>>>,
            pub _Position_k__BackingField: crate::System::Nullable_1<crate::UnityEngine::Vector3>,
            pub _Rotation_k__BackingField: crate::System::Nullable_1<crate::UnityEngine::Quaternion>,
        }
        methods {
            inst fn Equals_GameObjectCreationParameters1(that: __il::Gc<crate::Zenject::GameObjectCreationParameters>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(other: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New();
            static fn NoDomainReloadInit();
            inst fn _ctor() = ".ctor";
            static fn get_Default() -> __il::Gc<crate::Zenject::GameObjectCreationParameters>;
            inst fn get_GroupName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ParentTransform() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_ParentTransformGetter() -> __il::Gc<crate::System::Func_2<__il::Gc<crate::Zenject::InjectContext>, __il::Gc<crate::UnityEngine::Transform>>>;
            inst fn get_Position() -> crate::System::Nullable_1<crate::UnityEngine::Vector3>;
            inst fn get_Rotation() -> crate::System::Nullable_1<crate::UnityEngine::Quaternion>;
            static fn op_Equality(left: __il::Gc<crate::Zenject::GameObjectCreationParameters>, right: __il::Gc<crate::Zenject::GameObjectCreationParameters>) -> bool;
            static fn op_Inequality(left: __il::Gc<crate::Zenject::GameObjectCreationParameters>, right: __il::Gc<crate::Zenject::GameObjectCreationParameters>) -> bool;
            inst fn set_GroupName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Name(value: __il::Gc<__il::Il2CppString>);
            inst fn set_ParentTransform(value: __il::Gc<crate::UnityEngine::Transform>);
            inst fn set_ParentTransformGetter(value: __il::Gc<crate::System::Func_2<__il::Gc<crate::Zenject::InjectContext>, __il::Gc<crate::UnityEngine::Transform>>>);
            inst fn set_Position(value: crate::System::Nullable_1<crate::UnityEngine::Vector3>);
            inst fn set_Rotation(value: crate::System::Nullable_1<crate::UnityEngine::Quaternion>);
        }
    }
}
