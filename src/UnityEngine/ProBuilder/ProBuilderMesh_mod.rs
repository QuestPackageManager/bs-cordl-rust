use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+ProBuilderMesh")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "ProBuilderMesh", feature = "UnityEngine+ProBuilder+ProBuilderMesh")]
    class ProBuilderMesh: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub m_MeshFormatVersion: i32,
            pub m_Faces: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>,
            pub m_SharedVertices: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::SharedVertex>>>,
            pub m_CacheValid: crate::UnityEngine::ProBuilder::ProBuilderMesh_CacheValidState,
            pub m_SharedVertexLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, i32>>,
            pub m_SharedTextures: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::SharedVertex>>>,
            pub m_SharedTextureLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, i32>>,
            pub m_Positions: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>,
            pub m_Textures0: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>,
            pub m_Textures2: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>,
            pub m_Textures3: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>,
            pub m_Tangents: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub m_Normals: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>,
            pub m_Colors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>,
            pub _userCollisions_k__BackingField: bool,
            pub m_UnwrapParameters: __il::Gc<crate::UnityEngine::ProBuilder::UnwrapParameters>,
            pub m_PreserveMeshAssetOnDestroy: bool,
            pub assetGuid: __il::Gc<__il::Il2CppString>,
            pub m_Mesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub m_MeshRenderer: __il::Gc<crate::UnityEngine::MeshRenderer>,
            pub m_MeshFilter: __il::Gc<crate::UnityEngine::MeshFilter>,
            pub m_VersionIndex: u16,
            pub m_InstanceVersionIndex: u16,
            pub m_IsSelectable: bool,
            pub m_SelectedFaces: __il::Gc<__il::Il2CppArray<i32>>,
            pub m_SelectedEdges: __il::Gc<__il::Il2CppArray<crate::UnityEngine::ProBuilder::Edge>>,
            pub m_SelectedVertices: __il::Gc<__il::Il2CppArray<i32>>,
            pub m_SelectedCacheDirty: bool,
            pub m_SelectedSharedVerticesCount: i32,
            pub m_SelectedCoincidentVertexCount: i32,
            pub m_SelectedSharedVertices: __il::Gc<crate::System::Collections::Generic::HashSet_1<i32>>,
            pub m_SelectedCoincidentVertices: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
        }
        consts {
            k_HelpUrl: &'static str = "https://docs.unity3d.com/Packages/com.unity.probuilder@latest";
            k_IconPath: &'static str = "Packages/com.unity.probuilder/Editor Default Resources/Icons/EditableMesh/EditableMesh.png";
            k_MeshFilterHideFlags: i32 = 10i32;
            k_MeshFormatVersion: i32 = 2i32;
            k_MeshFormatVersionAutoUVScaleOffset: i32 = 2i32;
            k_MeshFormatVersionSubmeshMaterialRefactor: i32 = 1i32;
            k_UVChannelCount: i32 = 4i32;
            k_UnitializedVersionIndex: u16 = 0u16;
            maxVertexCount: u32 = 65535u32;
        }
        types {
            #[cfg(feature = "UnityEngine+ProBuilder+ProBuilderMesh+CacheValidState")]
            pub CacheValidState = crate::UnityEngine::ProBuilder::ProBuilderMesh_CacheValidState;
            #[cfg(feature = "UnityEngine+ProBuilder+ProBuilderMesh+NonVersionedEditScope")]
            pub NonVersionedEditScope = crate::UnityEngine::ProBuilder::ProBuilderMesh_NonVersionedEditScope;
        }
        methods {
            inst fn AddSharedVertex(vertex: __il::Gc<crate::UnityEngine::ProBuilder::SharedVertex>);
            inst fn AddToFaceSelection(index: i32);
            inst fn AddToSharedVertex(sharedVertexHandle: i32, vertex: i32);
            inst fn Awake();
            inst fn CacheSelection();
            inst fn Clear();
            inst fn ClearSelection();
            inst fn CopyFrom(other: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>);
            static fn CreateInstanceWithPoints(positions: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>) -> __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>;
            static fn Create_0() -> __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh> = "Create";
            static fn Create_IEnumerable_1_IEnumerable_1_1(positions: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::Vector3>>, faces: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>) -> __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh> = "Create";
            static fn Create_IList_1_IList_1_IList_1_IList_1_IList_1_2(vertices: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::Vertex>>>, faces: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>, sharedVertices: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::SharedVertex>>>, sharedTextures: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::SharedVertex>>>, materials: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::Material>>>) -> __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh> = "Create";
            inst fn DestroyUnityMesh();
            inst fn EnsureMeshColliderIsAssigned();
            inst fn EnsureMeshFilterIsAssigned();
            inst fn FinalizeToMesh(usedInParticleSystem: bool);
            inst fn GeometryWithPoints(points: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>);
            inst fn GetActiveEdge() -> crate::UnityEngine::ProBuilder::Edge;
            inst fn GetActiveFace() -> __il::Gc<crate::UnityEngine::ProBuilder::Face>;
            inst fn GetActiveVertex() -> i32;
            inst fn GetCoincidentVertices_IEnumerable_1_0(vertices: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>) -> __il::Gc<crate::System::Collections::Generic::List_1<i32>> = "GetCoincidentVertices";
            inst fn GetCoincidentVertices_IEnumerable_1_List_1_1(faces: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>, coincident: __il::Gc<crate::System::Collections::Generic::List_1<i32>>) = "GetCoincidentVertices";
            inst fn GetCoincidentVertices_IEnumerable_1_List_1_2(edges: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::ProBuilder::Edge>>, coincident: __il::Gc<crate::System::Collections::Generic::List_1<i32>>) = "GetCoincidentVertices";
            inst fn GetCoincidentVertices_IEnumerable_1_List_1_3(vertices: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>, coincident: __il::Gc<crate::System::Collections::Generic::List_1<i32>>) = "GetCoincidentVertices";
            inst fn GetCoincidentVertices_i32_List_1_4(vertex: i32, coincident: __il::Gc<crate::System::Collections::Generic::List_1<i32>>) = "GetCoincidentVertices";
            inst fn GetColors() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>;
            inst fn GetNormals() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>;
            inst fn GetSelectedFaces() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>;
            inst fn GetSharedVertexHandle(vertex: i32) -> i32;
            inst fn GetSharedVertexHandles(vertices: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>) -> __il::Gc<crate::System::Collections::Generic::HashSet_1<i32>>;
            inst fn GetTangents() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>;
            inst fn GetUVs_List_1_0(channel: i32, uvs: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>) = "GetUVs";
            inst fn GetUVs_i32_1(channel: i32) -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<crate::UnityEngine::Vector2>> = "GetUVs";
            inst fn GetUnusedTextureGroup(i: i32) -> i32;
            inst fn GetVertices(indexes: __il::Gc<crate::System::Collections::Generic::IList_1<i32>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::Vertex>>>;
            inst fn GetVerticesInList(vertices: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::Vertex>>>);
            inst fn HasArrays(channels: crate::UnityEngine::ProBuilder::MeshArrays) -> bool;
            inst fn IncrementVersionIndex();
            inst fn InvalidateCaches();
            inst fn InvalidateFaces();
            inst fn InvalidateSharedTextureLookup();
            inst fn InvalidateSharedVertexLookup();
            static fn IsValidTextureGroup(group: i32) -> bool;
            inst fn MakeUnique();
            ctor fn New();
            inst fn OnDestroy();
            inst fn Rebuild();
            inst fn RebuildWithPositionsAndFaces(vertices: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::Vector3>>, faces: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>);
            inst fn Refresh(mask: crate::UnityEngine::ProBuilder::RefreshMask);
            inst fn RefreshColors();
            inst fn RefreshNormals();
            inst fn RefreshTangents();
            inst fn RefreshUV(facesToRefresh: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>);
            inst fn RemoveFromFaceSelectionAtIndex(index: i32);
            inst fn Reset();
            inst fn SetFaceColor(face: __il::Gc<crate::UnityEngine::ProBuilder::Face>, color: crate::UnityEngine::Color);
            inst fn SetGroupUV(settings: crate::UnityEngine::ProBuilder::AutoUnwrapSettings, group: i32);
            inst fn SetMaterial(faces: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>, material: __il::Gc<crate::UnityEngine::Material>);
            inst fn SetSelectedEdges(edges: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::ProBuilder::Edge>>);
            inst fn SetSelectedFaces_IEnumerable_1_0(selected: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>) = "SetSelectedFaces";
            inst fn SetSelectedFaces_IEnumerable_1_1(selected: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>) = "SetSelectedFaces";
            inst fn SetSelectedVertices(vertices: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>);
            inst fn SetSharedTextures(indexes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<i32, i32>>>);
            inst fn SetSharedVertices(indexes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<i32, i32>>>);
            inst fn SetTexturesCoincident(vertices: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>);
            inst fn SetUVs(channel: i32, uvs: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>);
            inst fn SetVertices(vertices: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::Vertex>>>, applyMesh: bool);
            inst fn SetVerticesCoincident(vertices: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>);
            inst fn ToMesh(preferredTopology: crate::UnityEngine::MeshTopology);
            inst fn UnusedElementGroup(i: i32) -> i32;
            inst fn _SetSelectedFaces_b__247_0(x: __il::Gc<crate::UnityEngine::ProBuilder::Face>) -> i32 = "<SetSelectedFaces>b__247_0";
            inst fn _SetSelectedFaces_b__248_0(x: i32) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>> = "<SetSelectedFaces>b__248_0";
            inst fn _SetSelectedFaces_b__248_1(x: i32) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::ProBuilder::Edge>> = "<SetSelectedFaces>b__248_1";
            inst fn _ctor() = ".ctor";
            inst fn _set_selectedFacesInternal_b__233_0(x: __il::Gc<crate::UnityEngine::ProBuilder::Face>) -> i32 = "<set_selectedFacesInternal>b__233_0";
            static fn add_componentHasBeenReset(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>>>);
            static fn add_componentWillBeDestroyed(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>>>);
            static fn add_elementSelectionChanged(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>>>);
            static fn add_meshWasInitialized(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>>>);
            static fn add_meshWillBeDestroyed(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>>>);
            inst fn get_colors() -> __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Color>>;
            inst fn get_colorsInternal() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>;
            inst fn get_edgeCount() -> i32;
            inst fn get_faceCount() -> i32;
            inst fn get_faces() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>;
            inst fn get_facesInternal() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>;
            inst fn get_filter() -> __il::Gc<crate::UnityEngine::MeshFilter>;
            inst fn get_id() -> i32;
            inst fn get_indexCount() -> i32;
            inst fn get_mesh() -> __il::Gc<crate::UnityEngine::Mesh>;
            inst fn get_meshFormatVersion() -> i32;
            inst fn get_meshSyncState() -> crate::UnityEngine::ProBuilder::MeshSyncState;
            inst fn get_nonSerializedVersionIndex() -> u16;
            inst fn get_normals() -> __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector3>>;
            inst fn get_normalsInternal() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>;
            inst fn get_positions() -> __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector3>>;
            inst fn get_positionsInternal() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>;
            inst fn get_preserveMeshAssetOnDestroy() -> bool;
            inst fn get_renderer() -> __il::Gc<crate::UnityEngine::MeshRenderer>;
            inst fn get_selectable() -> bool;
            inst fn get_selectedCoincidentVertexCount() -> i32;
            inst fn get_selectedCoincidentVertices() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>;
            inst fn get_selectedEdgeCount() -> i32;
            inst fn get_selectedEdges() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<crate::UnityEngine::ProBuilder::Edge>>;
            inst fn get_selectedEdgesInternal() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::ProBuilder::Edge>>;
            inst fn get_selectedFaceCount() -> i32;
            inst fn get_selectedFaceIndexes() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<i32>>;
            inst fn get_selectedFaceIndicesInternal() -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn get_selectedFacesInternal() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>;
            inst fn get_selectedIndexesInternal() -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn get_selectedSharedVertices() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>;
            inst fn get_selectedSharedVerticesCount() -> i32;
            inst fn get_selectedVertexCount() -> i32;
            inst fn get_selectedVertices() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<i32>>;
            inst fn get_sharedTextureLookup() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, i32>>;
            inst fn get_sharedTextures() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::SharedVertex>>>;
            inst fn get_sharedVertexLookup() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, i32>>;
            inst fn get_sharedVertices() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::SharedVertex>>>;
            inst fn get_sharedVerticesInternal() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::SharedVertex>>>;
            inst fn get_tangents() -> __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector4>>;
            inst fn get_tangentsInternal() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>;
            inst fn get_textures() -> __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector2>>;
            inst fn get_textures2Internal() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>;
            inst fn get_textures3Internal() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>;
            inst fn get_texturesInternal() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>;
            inst fn get_triangleCount() -> i32;
            inst fn get_unwrapParameters() -> __il::Gc<crate::UnityEngine::ProBuilder::UnwrapParameters>;
            inst fn get_userCollisions() -> bool;
            inst fn get_versionIndex() -> u16;
            inst fn get_vertexCount() -> i32;
            static fn remove_componentHasBeenReset(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>>>);
            static fn remove_componentWillBeDestroyed(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>>>);
            static fn remove_elementSelectionChanged(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>>>);
            static fn remove_meshWasInitialized(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>>>);
            static fn remove_meshWillBeDestroyed(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>>>);
            inst fn set_colors(value: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Color>>);
            inst fn set_colorsInternal(value: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>);
            inst fn set_faces(value: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>);
            inst fn set_facesInternal(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>);
            inst fn set_mesh(value: __il::Gc<crate::UnityEngine::Mesh>);
            inst fn set_normalsInternal(value: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>);
            inst fn set_positions(value: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector3>>);
            inst fn set_positionsInternal(value: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>);
            inst fn set_preserveMeshAssetOnDestroy(value: bool);
            inst fn set_selectable(value: bool);
            inst fn set_selectedEdgesInternal(value: __il::Gc<__il::Il2CppArray<crate::UnityEngine::ProBuilder::Edge>>);
            inst fn set_selectedFaceIndicesInternal(value: __il::Gc<__il::Il2CppArray<i32>>);
            inst fn set_selectedFacesInternal(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>);
            inst fn set_selectedIndexesInternal(value: __il::Gc<__il::Il2CppArray<i32>>);
            inst fn set_sharedTextures(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::SharedVertex>>>);
            inst fn set_sharedVertices(value: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::SharedVertex>>>);
            inst fn set_sharedVerticesInternal(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::SharedVertex>>>);
            inst fn set_tangents(value: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector4>>);
            inst fn set_tangentsInternal(value: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>);
            inst fn set_textures(value: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector2>>);
            inst fn set_textures2Internal(value: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>);
            inst fn set_textures3Internal(value: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>);
            inst fn set_texturesInternal(value: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>);
            inst fn set_unwrapParameters(value: __il::Gc<crate::UnityEngine::ProBuilder::UnwrapParameters>);
            inst fn set_userCollisions(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+ProBuilderMesh+CacheValidState")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "ProBuilderMesh/CacheValidState")]
    enum ProBuilderMesh_CacheValidState: u8 {
        SharedVertex = 1u8,
        SharedTexture = 2u8,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+ProBuilderMesh+NonVersionedEditScope")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "ProBuilderMesh/NonVersionedEditScope", feature = "UnityEngine+ProBuilder+ProBuilderMesh+NonVersionedEditScope")]
    struct ProBuilderMesh_NonVersionedEditScope {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>,
            pub m_VersionIndex: u16,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>) = ".ctor";
        }
    }
}
