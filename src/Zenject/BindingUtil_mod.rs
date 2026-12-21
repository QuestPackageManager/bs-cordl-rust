use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+BindingUtil")]
cordl_type! {
    #[il2cpp("Zenject", "BindingUtil", feature = "Zenject+BindingUtil")]
    class BindingUtil: __il::Il2CppObject {
        methods {
            static fn AssertConcreteTypeListIsNotEmpty(concreteTypes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>);
            static fn AssertDerivesFromUnityObject_1<T>() = "AssertDerivesFromUnityObject";
            static fn AssertDerivesFromUnityObject_IEnumerable_1_0(types: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>) = "AssertDerivesFromUnityObject";
            static fn AssertDerivesFromUnityObject_Type2(_cordl_type: __il::Gc<crate::System::Type>) = "AssertDerivesFromUnityObject";
            static fn AssertInstanceDerivesFromOrEqual_IEnumerable_1_0(instance: __il::Gc<__il::Il2CppObject>, parentTypes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>) = "AssertInstanceDerivesFromOrEqual";
            static fn AssertInstanceDerivesFromOrEqual_Type1(instance: __il::Gc<__il::Il2CppObject>, baseType: __il::Gc<crate::System::Type>) = "AssertInstanceDerivesFromOrEqual";
            static fn AssertIsComponent_1<T>() = "AssertIsComponent";
            static fn AssertIsComponent_IEnumerable_1_0(types: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>) = "AssertIsComponent";
            static fn AssertIsComponent_Type2(_cordl_type: __il::Gc<crate::System::Type>) = "AssertIsComponent";
            static fn AssertIsDerivedFromType(concreteType: __il::Gc<crate::System::Type>, parentType: __il::Gc<crate::System::Type>);
            static fn AssertIsDerivedFromTypes_IEnumerable_1_1(concreteTypes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>, parentTypes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>) = "AssertIsDerivedFromTypes";
            static fn AssertIsDerivedFromTypes_IEnumerable_1_InvalidBindResponses0(concreteTypes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>, parentTypes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>, invalidBindResponse: crate::Zenject::InvalidBindResponses) = "AssertIsDerivedFromTypes";
            static fn AssertIsDerivedFromTypes_Type2(concreteType: __il::Gc<crate::System::Type>, parentTypes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>) = "AssertIsDerivedFromTypes";
            static fn AssertIsInterfaceOrComponent_1<T>() = "AssertIsInterfaceOrComponent";
            static fn AssertIsInterfaceOrComponent_IEnumerable_1_0(types: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>) = "AssertIsInterfaceOrComponent";
            static fn AssertIsInterfaceOrComponent_Type2(_cordl_type: __il::Gc<crate::System::Type>) = "AssertIsInterfaceOrComponent";
            static fn AssertIsInterfaceOrScriptableObject_1<T>() = "AssertIsInterfaceOrScriptableObject";
            static fn AssertIsInterfaceOrScriptableObject_IEnumerable_1_0(types: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>) = "AssertIsInterfaceOrScriptableObject";
            static fn AssertIsInterfaceOrScriptableObject_Type2(_cordl_type: __il::Gc<crate::System::Type>) = "AssertIsInterfaceOrScriptableObject";
            static fn AssertIsNotAbstract_1<T>() = "AssertIsNotAbstract";
            static fn AssertIsNotAbstract_IEnumerable_1_0(types: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>) = "AssertIsNotAbstract";
            static fn AssertIsNotAbstract_Type2(_cordl_type: __il::Gc<crate::System::Type>) = "AssertIsNotAbstract";
            static fn AssertIsNotComponent_1<T>() = "AssertIsNotComponent";
            static fn AssertIsNotComponent_IEnumerable_1_0(types: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>) = "AssertIsNotComponent";
            static fn AssertIsNotComponent_Type2(_cordl_type: __il::Gc<crate::System::Type>) = "AssertIsNotComponent";
            static fn AssertIsValidGameObject(gameObject: __il::Gc<crate::UnityEngine::GameObject>);
            static fn AssertIsValidPrefab(prefab: __il::Gc<crate::UnityEngine::Object>);
            static fn AssertIsValidResourcePath(resourcePath: __il::Gc<__il::Il2CppString>);
            static fn AssertTypesAreNotAbstract(types: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>);
            static fn AssertTypesAreNotComponents(types: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>);
            static fn CreateCachedProvider(creator: __il::Gc<crate::Zenject::IProvider>) -> __il::Gc<crate::Zenject::IProvider>;
        }
    }
}
