use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+ResourcesData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule.NativeRenderPassCompiler", "ResourcesData", feature = "UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+ResourcesData")]
    class ResourcesData: __il::Il2CppObject {
        fields {
            pub unversionedData: __il::Gc<__il::Il2CppArray<crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::ResourceUnversionedData>>>,
            pub versionedData: __il::Gc<__il::Il2CppArray<crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::ResourceVersionedData>>>,
            pub readerData: __il::Gc<__il::Il2CppArray<crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::ResourceReaderData>>>,
            pub MaxVersions: __il::Gc<__il::Il2CppArray<i32>>,
            pub MaxReaders: __il::Gc<__il::Il2CppArray<i32>>,
            pub resourceNames: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::Name>>>>,
        }
        methods {
            inst fn AllocateAndResizeNativeListIfNeeded<T>(nativeList: __il::ByRefMut<crate::Unity::Collections::NativeList_1<T>>, _cordl_size: i32, options: crate::Unity::Collections::NativeArrayOptions);
            inst fn Clear();
            inst fn Dispose();
            inst fn Index(h: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>) -> i32;
            inst fn IndexReader(h: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>, readerID: i32) -> i32;
            inst fn Initialize(resources: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Item(h: crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle) -> crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::ResourceVersionedData as __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::ResourceVersionedData>;
        }
    }
}
