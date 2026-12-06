import type { CatSkinConfig } from './catSkins';

export type AccessorySlot = 'headTop' | 'face' | 'neck';
export type AccessoryTabSlot = AccessorySlot | 'headset';
export type CatDimension = '3d' | '2d';

export interface AccessoryTransform {
  x: number;
  y: number;
  scale: number;
}

export interface CustomSlotAccessory {
  id: string;
  slot: AccessoryTabSlot;
  name: string;
  dataUrl: string;
}

export interface CustomStickerConfig {
  dataUrl: string;
  name: string;
  x: number;
  y: number;
  scale: number;
  rotationDeg: number;
}

export interface AccessoryLoadout {
  headTop: string | null;
  headTopColor?: string;
  headTopAccent?: string;
  face: string | null;
  neck: string | null;
  neckColor?: string;
  neckAccent?: string;
  headset?: boolean;
  customSticker?: CustomStickerConfig | null;
  transforms?: Partial<Record<AccessoryTabSlot, AccessoryTransform>>;
  customSlotAccessories?: Partial<Record<AccessoryTabSlot, CustomSlotAccessory | null>>;
  customSlotMeta?: Partial<Record<AccessoryTabSlot, { id: string; slot: AccessoryTabSlot; name: string }>>;
}

export interface AccessoryCatalogItem {
  id: string;
  slot: AccessorySlot;
  dimensions?: CatDimension[];
  name: string;
  author: string;
  description: string;
  defaultColor: string;
  defaultAccent: string;
  recolorable: boolean;
  tags: string[];
  adopts: number;
  emoji: string;
}

export type CatPart2DId =
  | 'ears'
  | 'head'
  | 'leftArm'
  | 'rightArm'
  | 'body'
  | 'hindLegs'
  | 'tail';

export type CatDiagramNodeId = CatPart2DId | 'eyes';

export interface CustomPart2DData {
  part: CatPart2DId;
  sourceDataUrl: string;
  croppedDataUrl: string;
  offsetX: number;
  offsetY: number;
  scale: number;
  rotationDeg: number;
  flipX: boolean;
  keepDynamicFace?: boolean;
}

export type CustomCatParts2D = Partial<Record<CatPart2DId, CustomPart2DData>>;

export interface PlazaAdoptPackage {
  schemaVersion: 1;
  kind: 'kurocat_skin_package';
  shortCode: string;
  id: string;
  title: string;
  author: string;
  description: string;
  dimensions: CatDimension[];
  preferredMode: CatDimension;
  skin: CatSkinConfig;
  accessories: AccessoryLoadout;
  customParts2D?: CustomCatParts2D;
  customParts3D?: CustomCatParts2D;
  updatedAt?: string;
}

export interface WardrobeImportedSkin {
  id: string;
  shortCode: string;
  name: string;
  author: string;
  description: string;
  dimensions: CatDimension[];
  preferredMode: CatDimension;
  skin: CatSkinConfig;
  accessories: AccessoryLoadout;
  hasCustomParts2D: boolean;
  hasCustomParts3D?: boolean;
  importedAt: number;
}

export interface WardrobeImportedAccessory {
  id: string;
  sourceSkinId?: string | null;
  dimension?: CatDimension;
  slot: AccessoryTabSlot;
  accessoryId: string;
  name: string;
  color?: string | null;
  accent?: string | null;
  transform?: AccessoryTransform | null;
  hasCustomImage: boolean;
  importedAt: number;
}

export interface WardrobeState {
  plazaBaseUrl: string;
  activeAccessories: AccessoryLoadout;
  activeAssetSkinId?: string | null;
  skinAccessories?: Record<string, AccessoryLoadout>;
  skinAssetOwners?: Record<string, string>;
  importedSkins: WardrobeImportedSkin[];
  importedAccessories: WardrobeImportedAccessory[];
}

export interface WardrobeSkinAssets {
  customParts2D?: CustomCatParts2D;
  customParts3D?: CustomCatParts2D;
  customSlotAccessories?: Partial<Record<AccessoryTabSlot, CustomSlotAccessory | null>>;
  customSticker?: CustomStickerConfig | null;
}

export function createEmptyLoadout(): AccessoryLoadout {
  return {
    headTop: null,
    face: null,
    neck: null,
    headset: false,
  };
}

/**
 * Safari 13–15.3 (macOS 10.15–12.2 WKWebView) & Kylin WebKitGTK 2.28-safe deep clone
 * for JSON-serializable wardrobe payloads (skins, loadouts, custom parts).
 */
export function cloneWardrobeData<T>(value: T): T {
  if (value === undefined || value === null || typeof value !== 'object') {
    return value;
  }
  return JSON.parse(JSON.stringify(value)) as T;
}
