import iconThemeOverrides from './iconThemeOverrides.json'

export type IconEntry = {
  id: string
  label: string
  category: 'ACE' | 'BACnet' | 'Brick' | 'REC' | 'S223' | 'Product' | 'Compare'
  source: string
  aliases?: string[]
}

/** The background the icon will be drawn on. Omitted means the original dark-background asset. */
export type IconTheme = 'dark' | 'light'

export type GraphNodeStyle = {
  type: string
  label: string
  color: string
  shape: 'image' | 'dot' | 'hexagon' | 'diamond' | 'triangleDown'
  size: number
  icon?: string
  category: IconEntry['category']
}

export type GraphEdgeStyle = {
  predicate: string
  label: string
  color: string
  dashed?: boolean
}

export const iconModules = import.meta.glob('../assets/icons/*.svg', {
  eager: true,
  query: '?url',
  import: 'default',
}) as Record<string, string>

const lightIconModules = import.meta.glob('../assets/icons/light/*.svg', {
  eager: true,
  query: '?url',
  import: 'default',
}) as Record<string, string>

const contrastIconIds = new Set(Object.keys(iconThemeOverrides))

function iconPath(id: string, theme: IconTheme) {
  // Stable artwork uses the exact same URL in both themes, including identities.
  return theme === 'light' && contrastIconIds.has(id)
    ? lightIconModules[`../assets/icons/light/${id}.svg`]
    : iconModules[`../assets/icons/${id}.svg`]
}

export const iconLibrary: IconEntry[] = [
  { id: 'ace-organization', label: 'Organization', category: 'ACE', source: 'Aerodrome' },
  { id: 'ace-gateway', label: 'Gateway', category: 'ACE', source: 'Aerodrome' },
  { id: 'ace-device', label: 'Device', category: 'ACE', source: 'Aerodrome' },
  { id: 'ace-datapoint', label: 'Data Point', category: 'ACE', source: 'Aerodrome' },
  { id: 'ace-observable-property', label: 'Observable Property', category: 'ACE', source: 'Aerodrome' },
  { id: 'ace-controllable-property', label: 'Controllable Property', category: 'ACE', source: 'Aerodrome' },
  { id: 'ace-document', label: 'Document', category: 'ACE', source: 'Aerodrome' },
  { id: 'ace-image', label: 'Image', category: 'ACE', source: 'Aerodrome' },
  { id: 'ace-generic-asset', label: 'Generic Asset', category: 'ACE', source: 'Aerodrome' },
  { id: 'ace-constraint-shape', label: 'Constraint Shape', category: 'ACE', source: 'Aerodrome' },
  { id: 'ace-policy-rule', label: 'Policy Rule', category: 'ACE', source: 'Aerodrome' },
  { id: 'ace-action-definition', label: 'Action Definition', category: 'ACE', source: 'Aerodrome' },
  { id: 'ace-action-execution', label: 'Action Execution', category: 'ACE', source: 'Aerodrome' },
  { id: 'ace-thing', label: 'Thing', category: 'ACE', source: 'Aerodrome' },
  { id: 'bacnet-router-gh', label: 'BACnet Router', category: 'BACnet', source: 'Aerodrome / Grasshopper', aliases: ['router'] },
  { id: 'bacnet-network', label: 'BACnet Network', category: 'BACnet', source: 'Aerodrome / Grasshopper', aliases: ['network'] },
  { id: 'bacnet-subnet', label: 'BACnet Subnet', category: 'BACnet', source: 'Aerodrome / Grasshopper', aliases: ['lan'] },
  { id: 'bacnet-device', label: 'BACnet Device', category: 'BACnet', source: 'Aerodrome / Grasshopper', aliases: ['device'] },
  { id: 'bacnet-bbmd-on', label: 'BBMD On', category: 'BACnet', source: 'Aerodrome / Grasshopper', aliases: ['bbmd-on'] },
  { id: 'bacnet-bbmd-off', label: 'BBMD Off', category: 'BACnet', source: 'Aerodrome / Grasshopper', aliases: ['bbmd-off'] },
  { id: 'brick-air-handling-unit', label: 'Air Handling Unit', category: 'Brick', source: 'Aerodrome' },
  { id: 'brick-chiller', label: 'Chiller', category: 'Brick', source: 'Aerodrome' },
  { id: 'brick-boiler', label: 'Boiler', category: 'Brick', source: 'Aerodrome' },
  { id: 'brick-cooling-tower', label: 'Cooling Tower', category: 'Brick', source: 'Aerodrome' },
  { id: 'brick-pump', label: 'Pump', category: 'Brick', source: 'Aerodrome' },
  { id: 'brick-fan', label: 'Fan', category: 'Brick', source: 'Aerodrome' },
  { id: 'brick-valve', label: 'Valve / Damper', category: 'Brick', source: 'Aerodrome' },
  { id: 'brick-temperature-sensor', label: 'Temperature Sensor', category: 'Brick', source: 'Aerodrome' },
  { id: 'brick-humidity-sensor', label: 'Humidity Sensor', category: 'Brick', source: 'Aerodrome' },
  { id: 'brick-pressure-sensor', label: 'Pressure Sensor', category: 'Brick', source: 'Aerodrome' },
  { id: 'brick-flow-sensor', label: 'Flow Sensor', category: 'Brick', source: 'Aerodrome' },
  { id: 'brick-co2-sensor', label: 'CO2 Sensor', category: 'Brick', source: 'Aerodrome' },
  { id: 'brick-power-sensor', label: 'Power Sensor', category: 'Brick', source: 'Aerodrome' },
  { id: 'rec-building', label: 'Building', category: 'REC', source: 'Aerodrome' },
  { id: 'rec-floor', label: 'Floor', category: 'REC', source: 'Aerodrome' },
  { id: 'rec-room', label: 'Room', category: 'REC', source: 'Aerodrome' },
  { id: 's223-equipment', label: 'S223 Equipment', category: 'S223', source: 'Aerodrome' },
  { id: 's223-connection-point', label: 'S223 Connection Point', category: 'S223', source: 'Aerodrome' },
  { id: 's223-connection', label: 'S223 Connection', category: 'S223', source: 'Aerodrome' },
  { id: 'grasshopper-icon', label: 'Grasshopper', category: 'Product', source: 'Grasshopper' },
  { id: 'sentinel-logomark', label: 'Sentinel', category: 'Product', source: 'Sentinel' },
  { id: 'added', label: 'Added', category: 'Compare', source: 'Grasshopper / Sentinel' },
  { id: 'removed', label: 'Removed', category: 'Compare', source: 'Grasshopper / Sentinel' },
  { id: 'device-add', label: 'Device Added', category: 'Compare', source: 'Grasshopper / Sentinel' },
  { id: 'device-sub', label: 'Device Removed', category: 'Compare', source: 'Grasshopper / Sentinel' },
  { id: 'network-add', label: 'Network Added', category: 'Compare', source: 'Grasshopper / Sentinel' },
  { id: 'network-sub', label: 'Network Removed', category: 'Compare', source: 'Grasshopper / Sentinel' },
  { id: 'router-add', label: 'Router Added', category: 'Compare', source: 'Grasshopper / Sentinel' },
  { id: 'router-sub', label: 'Router Removed', category: 'Compare', source: 'Grasshopper / Sentinel' },
  { id: 'lan-add', label: 'Subnet Added', category: 'Compare', source: 'Grasshopper / Sentinel' },
  { id: 'lan-sub', label: 'Subnet Removed', category: 'Compare', source: 'Grasshopper / Sentinel' },
  { id: 'bbmd-on-add', label: 'BBMD On Added', category: 'Compare', source: 'Grasshopper / Sentinel' },
  { id: 'bbmd-on-sub', label: 'BBMD On Removed', category: 'Compare', source: 'Grasshopper / Sentinel' },
  { id: 'bbmd-off-add', label: 'BBMD Off Added', category: 'Compare', source: 'Grasshopper / Sentinel' },
  { id: 'bbmd-off-sub', label: 'BBMD Off Removed', category: 'Compare', source: 'Grasshopper / Sentinel' },
]

export const graphNodeStyles: GraphNodeStyle[] = [
  { type: 'ace:Organization', label: 'Organization', color: '#C1D301', shape: 'image', size: 28, icon: 'ace-organization', category: 'ACE' },
  { type: 'ace:Gateway', label: 'Gateway', color: '#C1D301', shape: 'image', size: 28, icon: 'ace-gateway', category: 'ACE' },
  { type: 'ace:Device', label: 'Device', color: '#F6511D', shape: 'image', size: 20, icon: 'bacnet-device', category: 'ACE' },
  { type: 'ace:DataPoint', label: 'Data Point', color: '#ADFCF9', shape: 'image', size: 14, icon: 'ace-datapoint', category: 'ACE' },
  { type: 'brick:Air_Handling_Unit', label: 'AHU', color: '#F97316', shape: 'image', size: 22, icon: 'brick-air-handling-unit', category: 'Brick' },
  { type: 'brick:Chiller', label: 'Chiller', color: '#1446A0', shape: 'image', size: 22, icon: 'brick-chiller', category: 'Brick' },
  { type: 'rec:Building', label: 'Building', color: '#0EA5E9', shape: 'image', size: 24, icon: 'rec-building', category: 'REC' },
  { type: 's223:Equipment', label: 'S223 Equipment', color: '#A855F7', shape: 'image', size: 20, icon: 's223-equipment', category: 'S223' },
  { type: 'bacnet:Router', label: 'Router', color: '#ADFCF9', shape: 'image', size: 20, icon: 'bacnet-router-gh', category: 'BACnet' },
  { type: 'bacnet:Network', label: 'Network', color: '#C1D301', shape: 'image', size: 24, icon: 'bacnet-network', category: 'BACnet' },
  { type: 'bacnet:Subnet', label: 'Subnet', color: '#FFFD94', shape: 'image', size: 18, icon: 'bacnet-subnet', category: 'BACnet' },
  { type: 'bacnet:BBMD', label: 'BBMD', color: '#0B5A87', shape: 'image', size: 20, icon: 'bacnet-bbmd-on', category: 'BACnet' },
]

export const graphEdgeStyles: GraphEdgeStyle[] = [
  { predicate: 'ace:hasDataPoint', label: 'Has Data Point', color: '#C1D301' },
  { predicate: 'ace:hasTimeseries', label: 'Has Timeseries', color: '#ADFCF9' },
  { predicate: 'brick:feeds', label: 'Feeds', color: '#0D9488' },
  { predicate: 'brick:hasPoint', label: 'Has Point', color: '#059669' },
  { predicate: 'bacnet:deviceOnNetwork', label: 'Device on Network', color: '#ADFCF9' },
  { predicate: 'bacnet:carriesNetwork', label: 'Carries Network', color: '#C1D301' },
  { predicate: 'bacnet:routesTo', label: 'Routes To', color: '#14AE5C' },
  { predicate: 'prov:wasDerivedFrom', label: 'Was Derived From', color: '#5A9DB0', dashed: true },
]

export function iconUrl(id?: string, theme: IconTheme = 'dark') {
  return id ? iconPath(id, theme) ?? '' : ''
}
