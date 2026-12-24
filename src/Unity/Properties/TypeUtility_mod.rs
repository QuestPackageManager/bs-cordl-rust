use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+TypeUtility")]
cordl_type! {
    #[il2cpp("Unity.Properties", "TypeUtility", feature = "Unity+Properties+TypeUtility")]
    class TypeUtility: __il::Il2CppObject {
        types {
            #[cfg(feature = "Unity+Properties+TypeUtility+Cache_1")]
            pub Cache_1<T> = crate::Unity::Properties::TypeUtility_Cache_1<T>;
            #[cfg(feature = "Unity+Properties+TypeUtility+ITypeConstructor")]
            ITypeConstructor = crate::Unity::Properties::TypeUtility_ITypeConstructor;
            #[cfg(feature = "Unity+Properties+TypeUtility+ITypeConstructor_1")]
            ITypeConstructor_1<T> = crate::Unity::Properties::TypeUtility_ITypeConstructor_1<T>;
            #[cfg(feature = "Unity+Properties+TypeUtility+NonConstructable")]
            pub NonConstructable = crate::Unity::Properties::TypeUtility_NonConstructable;
            #[cfg(feature = "Unity+Properties+TypeUtility+TypeConstructorVisitor")]
            pub TypeConstructorVisitor = crate::Unity::Properties::TypeUtility_TypeConstructorVisitor;
            #[cfg(feature = "Unity+Properties+TypeUtility+TypeConstructor_1")]
            pub TypeConstructor_1<T> = crate::Unity::Properties::TypeUtility_TypeConstructor_1<T>;
        }
        methods {
            static fn CanBeInstantiated_1<T>() -> bool = "CanBeInstantiated";
            static fn CanBeInstantiated_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> bool = "CanBeInstantiated";
            static fn CheckCanBeInstantiated_TypeUtility_ITypeConstructor_1_0<T>(constructor: __il::Gc<crate::Unity::Properties::TypeUtility_ITypeConstructor_1<T>>) = "CheckCanBeInstantiated";
            static fn CheckCanBeInstantiated_TypeUtility_ITypeConstructor_Type1(constructor: __il::Gc<crate::Unity::Properties::TypeUtility_ITypeConstructor>, _cordl_type: __il::Gc<crate::System::Type>) = "CheckCanBeInstantiated";
            static fn CheckIsAssignableFrom(_cordl_type: __il::Gc<crate::System::Type>, derivedType: __il::Gc<crate::System::Type>);
            static fn CreateTypeConstructor_1<T>() -> __il::Gc<crate::Unity::Properties::TypeUtility_ITypeConstructor_1<T>> = "CreateTypeConstructor";
            static fn CreateTypeConstructor_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Unity::Properties::TypeUtility_ITypeConstructor> = "CreateTypeConstructor";
            static fn GetRootType(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            static fn GetTypeConstructor_1<T>() -> __il::Gc<crate::Unity::Properties::TypeUtility_ITypeConstructor_1<T>> = "GetTypeConstructor";
            static fn GetTypeConstructor_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Unity::Properties::TypeUtility_ITypeConstructor> = "GetTypeConstructor";
            static fn GetTypeDisplayName_IReadOnlyList_1_ByRefMut1(_cordl_type: __il::Gc<crate::System::Type>, args: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Type>>>, argIndex: __il::ByRefMut<i32>) -> __il::Gc<__il::Il2CppString> = "GetTypeDisplayName";
            static fn GetTypeDisplayName_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppString> = "GetTypeDisplayName";
            static fn InstantiateArray_Type_i32_1<TArray>(derivedType: __il::Gc<crate::System::Type>, count: i32) -> TArray = "InstantiateArray";
            static fn InstantiateArray_i32_0<TArray>(count: i32) -> TArray = "InstantiateArray";
            static fn Instantiate_0<T>() -> T = "Instantiate";
            static fn Instantiate_Type1<T>(derivedType: __il::Gc<crate::System::Type>) -> T = "Instantiate";
            static fn SetExplicitInstantiationMethod<T>(constructor: __il::Gc<crate::System::Func_1<T>>);
            static fn TryInstantiateArray<TArray>(count: i32, instance: __il::ByRefMut<TArray>) -> bool;
            static fn TryInstantiate_ByRefMut0<T>(instance: __il::ByRefMut<T>) -> bool = "TryInstantiate";
            static fn TryInstantiate_Type_ByRefMut1<T>(derivedType: __il::Gc<crate::System::Type>, value: __il::ByRefMut<T>) -> bool = "TryInstantiate";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+TypeUtility+Cache_1")]
cordl_type! {
    #[il2cpp("Unity.Properties", "TypeUtility/Cache`1", feature = "Unity+Properties+TypeUtility+Cache_1")]
    struct TypeUtility_Cache_1<T>, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+TypeUtility+ITypeConstructor")]
cordl_type! {
    #[il2cpp("Unity.Properties", "TypeUtility/ITypeConstructor", feature = "Unity+Properties+TypeUtility+ITypeConstructor")]
    interface TypeUtility_ITypeConstructor, contract = TypeUtility_ITypeConstructor_Methods {
        methods {
            virtual(1) fn Instantiate() -> __il::Gc<__il::Il2CppObject>;
            virtual(0) fn get_CanBeInstantiated() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+TypeUtility+ITypeConstructor_1")]
cordl_type! {
    #[il2cpp("Unity.Properties", "TypeUtility/ITypeConstructor`1", feature = "Unity+Properties+TypeUtility+ITypeConstructor_1")]
    interface TypeUtility_ITypeConstructor_1<T>, contract = TypeUtility_ITypeConstructor_1_Methods {
        implements {
            crate::Unity::Properties::TypeUtility_ITypeConstructor,
        }
        methods {
            virtual(0) fn Instantiate() -> T;
            virtual(1) fn SetExplicitConstructor(constructor: __il::Gc<crate::System::Func_1<T>>);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+TypeUtility+NonConstructable")]
cordl_type! {
    #[il2cpp("Unity.Properties", "TypeUtility/NonConstructable", feature = "Unity+Properties+TypeUtility+NonConstructable")]
    class TypeUtility_NonConstructable: __il::Il2CppObject {
        implements {
            crate::Unity::Properties::TypeUtility_ITypeConstructor,
        }
        methods {
            inst fn Instantiate() -> __il::Gc<__il::Il2CppObject>;
            ctor fn New();
            inst fn Unity_Properties_TypeUtility_ITypeConstructor_get_CanBeInstantiated() -> bool = "Unity.Properties.TypeUtility.ITypeConstructor.get_CanBeInstantiated";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+TypeUtility+TypeConstructorVisitor")]
cordl_type! {
    #[il2cpp("Unity.Properties", "TypeUtility/TypeConstructorVisitor", feature = "Unity+Properties+TypeUtility+TypeConstructorVisitor")]
    class TypeUtility_TypeConstructorVisitor: __il::Il2CppObject {
        implements {
            crate::Unity::Properties::ITypeVisitor,
        }
        fields {
            pub TypeConstructor: __il::Gc<crate::Unity::Properties::TypeUtility_ITypeConstructor>,
        }
        methods {
            ctor fn New();
            inst fn Visit<TContainer>();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+TypeUtility+TypeConstructor_1")]
cordl_type! {
    #[il2cpp("Unity.Properties", "TypeUtility/TypeConstructor`1", feature = "Unity+Properties+TypeUtility+TypeConstructor_1")]
    class TypeUtility_TypeConstructor_1<T>: __il::Il2CppObject {
        implements {
            crate::Unity::Properties::TypeUtility_ITypeConstructor,
            crate::Unity::Properties::TypeUtility_ITypeConstructor_1<T>,
        }
        fields {
            pub m_ExplicitConstructor: __il::Gc<crate::System::Func_1<T>>,
            pub m_ImplicitConstructor: __il::Gc<crate::System::Func_1<T>>,
            pub m_OverrideConstructor: __il::Gc<crate::Unity::Properties::IConstructor_1<T>>,
        }
        methods {
            static fn CreateClassInstance() -> T;
            static fn CreateScriptableObjectInstance() -> T;
            static fn CreateValueTypeInstance() -> T;
            ctor fn New();
            inst fn SetExplicitConstructor(constructor: __il::Gc<crate::System::Func_1<T>>);
            inst fn SetImplicitConstructor();
            inst fn Unity_Properties_TypeUtility_ITypeConstructor_Instantiate() -> __il::Gc<__il::Il2CppObject> = "Unity.Properties.TypeUtility.ITypeConstructor.Instantiate";
            inst fn Unity_Properties_TypeUtility_ITypeConstructor_T__Instantiate() -> T = "Unity.Properties.TypeUtility.ITypeConstructor<T>.Instantiate";
            inst fn Unity_Properties_TypeUtility_ITypeConstructor_get_CanBeInstantiated() -> bool = "Unity.Properties.TypeUtility.ITypeConstructor.get_CanBeInstantiated";
            inst fn _ctor() = ".ctor";
        }
    }
}
