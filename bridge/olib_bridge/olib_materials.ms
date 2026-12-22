-- SPDX-License-Identifier: GPL-3.0-or-later
/*
    OpenLibrary bridge - materials, textures and interiors. Loaded after olib_core.ms; every global starts
    with olib_.

    olib_pbrMaterial name engine spec mapping wCm hCm randomize multi -> material
    olib_putMaterials mats target uvwMode xCm yCm zCm               -> "where|count|name"
    olib_slateShow mats                                             -> how many are new in Slate
    olib_interiorMaterial name engine osl exr preview size depth    -> material
    olib_putInterior mat target wCm hCm                             -> "where|count|name"
*/

-- (from Python come doubles: "200.0d0" cannot be decoded, so it goes through float)
fn olib_cm v = ( units.decodeValue (((v as float) as string) + "cm") )

-- Real sizes in a StandardUVGen (Bitmap and VRayBitmap).
fn olib_realCoords c wCm hCm =
(
    -- (U_Tiling is left alone: with the real scale on it is the same value as the width)
    try ( c.realWorldScale = true; c.realWorldWidth = olib_cm wCm; c.realWorldHeight = olib_cm hCm ) catch ()
)

-- The maps olib_texNode makes for the material at hand (to link their sizes at the end).
global olib_madeTex = #()

-- Names of the materials in the scene, the compact editor and the Slate views (lower case).
fn olib_usedMatNames =
(
    local out = #()
    try ( for m in sceneMaterials do appendIfUnique out (toLower m.name) ) catch ()
    try ( for m in meditMaterials do appendIfUnique out (toLower m.name) ) catch ()
    try
    (
        for i = 1 to sme.GetNumViews() do
        (
            local v = sme.GetView i
            for j = 1 to v.GetNumNodes() do
                try ( local r = (v.GetNode j).reference; if superClassOf r == material do appendIfUnique out (toLower r.name) ) catch ()
        )
    )
    catch ()
    out
)

-- The material of the scene, the compact editor or Slate called exactly nm (whatever the case).
fn olib_findMaterial nm =
(
    local hit = undefined
    local low = toLower nm
    try ( for m in sceneMaterials while hit == undefined where (toLower m.name) == low do hit = m ) catch ()
    if hit == undefined do
        try ( for m in meditMaterials while hit == undefined where (toLower m.name) == low do hit = m ) catch ()
    if hit == undefined do
    (
        try
        (
            for i = 1 to sme.GetNumViews() while hit == undefined do
            (
                local v = sme.GetView i
                for j = 1 to v.GetNumNodes() while hit == undefined do
                    try ( local r = (v.GetNode j).reference; if superClassOf r == material and (toLower r.name) == low do hit = r ) catch ()
            )
        )
        catch ()
    )
    hit
)

-- Whether that very material is in the scene, the compact editor or Slate already.
fn olib_matKnown m =
(
    local ok = false
    try ( for x in sceneMaterials while not ok where x == m do ok = true ) catch ()
    if not ok do try ( for x in meditMaterials while not ok where x == m do ok = true ) catch ()
    if not ok do
        try
        (
            for i = 1 to sme.GetNumViews() while not ok do
            (
                local v = sme.GetView i
                for j = 1 to v.GetNumNodes() while not ok do try ( ok = (v.GetNode j).reference == m ) catch ()
            )
        )
        catch ()
    ok
)

-- When there is a material of that name, the next free one: Name_01, Name_02...
fn olib_uniqueMatName nm =
(
    local used = olib_usedMatNames()
    if findItem used (toLower nm) == 0 then nm
    else
    (
        local i = 1
        local cand = nm + "_01"
        while findItem used (toLower cand) != 0 do
        (
            i += 1
            cand = nm + "_" + (formattedPrint i format:"02d")
        )
        cand
    )
)

-- Gives the property of every map the same controller: changing the size in one changes it in all
-- (the value the first one had is kept).
fn olib_shareCtrl owners prop ctrlClass =
(
    local c = undefined
    for o in owners do
    (
        try
        (
            local v = getProperty o prop
            if c == undefined then
            (
                c = ctrlClass()
                setPropertyController o prop c
                setProperty o prop v
            )
            else setPropertyController o prop c
        )
        catch ( format "OpenLibrary: % could not be linked: %\n" prop (getCurrentException()) )
    )
)

-- Links the real sizes (or the V-Ray triplanar size) of the maps of a material.
fn olib_linkSizes texs =
(
    local corona = #()
    local coords = #()
    local vtri = #()
    for t in texs where t != undefined do
    (
        if CoronaBitmap != undefined and classOf t == CoronaBitmap then
            ( if t.realWorldScale do append corona t )
        else if VRayTriplanarTex != undefined and classOf t == VRayTriplanarTex then
            append vtri t
        else if hasProperty t #coords do
            try ( if t.coords.realWorldScale do append coords t.coords ) catch ()
    )
    if corona.count > 1 do olib_shareCtrl corona #uvwScale Bezier_Point3
    -- in a StandardUVGen the real width and height are U_Tiling and V_Tiling
    if coords.count > 1 do ( olib_shareCtrl coords #U_Tiling Bezier_Float; olib_shareCtrl coords #V_Tiling Bezier_Float )
    if vtri.count > 1 do olib_shareCtrl vtri #size Bezier_Float
)

-- An image map of the engine. role: "color" or "data" (no gamma: normal, roughness...).
-- mapping "triplanar": projected on the three sides, with a tile of wCm centimetres.
-- mapping "realworld": the texture measures wCm x hCm (for a UVW Map with Real-World Map Size).
-- rnd: what goes before a V-Ray map (its UVW randomizer), or undefined.
fn olib_texNode f engine role mapping wCm hCm rnd:undefined =
(
    local t = undefined
    local nm = getFilenameFile f
    if engine == "corona" and CoronaBitmap != undefined then
    (
        t = CoronaBitmap filename:f
        t.name = nm
        if role != "color" do t.gamma = 1.0
        if mapping == "triplanar" do ( t.triplanarMapping = true; t.triplanarScale = olib_cm wCm )
        if mapping == "realworld" do ( t.realWorldScale = true; t.uvwScale = [olib_cm wCm, olib_cm hCm, 1] )
        append olib_madeTex t
    )
    else if engine == "vray" and VRayBitmap != undefined then
    (
        t = VRayBitmap HDRIMapName:f
        t.name = nm
        if role != "color" do t.color_space = 0
        if mapping == "realworld" do olib_realCoords t.coords wCm hCm
        -- (inside a triplanar, the mapping source is the triplanar's: one in the map would go round it)
        if rnd != undefined and mapping != "triplanar" do ( t.mapSource = rnd; t.mapSource_on = true )
        if mapping == "triplanar" do
        (
            local tp = VRayTriplanarTex texture:t size:(olib_cm wCm)
            tp.name = nm + " triplanar"
            if rnd != undefined do ( tp.mapSource = rnd; tp.mapSource_on = true )
            t = tp
        )
        append olib_madeTex t
    )
    else
    (
        t = Bitmaptexture fileName:f
        t.name = nm
        if role != "color" do try ( t.bitmap = openBitmap f gamma:1.0 ) catch ()
        if mapping == "realworld" do olib_realCoords t.coords wCm hCm
        append olib_madeTex t
    )
    t
)

-- Puts a map in a shared Corona map (triplanar, randomizer or MultiMap) and returns the output to wire next: the
-- main one for the first, Additional Output N for the others. Without a shared map, the map itself.
fn olib_wire shared tex =
(
    if shared == undefined or tex == undefined then tex
    else
    (
        local idx = 1
        local main = case (classOf shared) of
        (
            CoronaTriplanar: shared.texmapX
            CoronaMappingRandomizer: shared.input
            default: shared.texmaps[1]
        )
        if main == undefined then
            case (classOf shared) of
            (
                CoronaTriplanar: shared.texmapX = tex
                CoronaMappingRandomizer: shared.input = tex
                default: shared.texmaps[1] = tex
            )
        else
        (
            local n = shared.additionalOutputs + 1
            shared.additionalOutputs = n
            case (classOf shared) of
            (
                CoronaTriplanar: shared.additionalTexmapX[n] = tex
                CoronaMappingRandomizer: shared.additionalInput[n] = tex
                default: shared.additionalInputTexmap[n] = tex
            )
            idx = n + 1
        )
        MultiOutputChannelTexmapToTexmap sourceMap:shared outputChannelIndex:idx
    )
)

-- A map through the shared ones, from the inside out: randomizer, triplanar, MultiMap.
fn olib_wireAll chain tex =
(
    for shared in chain do tex = olib_wire shared tex
    tex
)

-- The maps every map of a Corona material goes through. The randomizer moves each element of the mesh to another
-- place of the texture; the MultiMap changes its hue and gamma a little.
fn olib_coronaChain matName mapping wCm randomize multi =
(
    local chain = #()
    if randomize and CoronaMappingRandomizer != undefined do
    (
        local r = CoronaMappingRandomizer()
        r.name = matName + " UVW random"
        r.randomizeInstance = false
        r.randomizeMeshElement = true
        r.offset_U_from = -0.5; r.offset_U_to = 0.5
        r.offset_V_from = -0.5; r.offset_V_to = 0.5
        r.lock_scale = false
        r.tiling_blending = 0.0
        r.legacyTilingRandomization = true
        append chain r
    )
    if (mapping == "triplanar" or mapping == "triplanar_real") and CoronaTriplanar != undefined do
    (
        local tri = CoronaTriplanar()
        tri.name = matName + " triplanar"
        -- with the real size in the maps, the triplanar only gives the position: scaled too, it would count twice
        tri.scale = if mapping == "triplanar" then olib_cm wCm else 1.0
        append chain tri
    )
    if multi and CoronaMultiMap != undefined do
    (
        local m = CoronaMultiMap()
        m.name = matName + " MultiMap"
        m.items = 1
        m.randomizeInstance = false
        m.randomizeMeshElement = true
        m.hueRandom = 0.5
        m.gammaRandom = 1.0
        append chain m
    )
    chain
)

-- The same two for V-Ray: the randomizer is the mapping source of each map, whose coordinates it takes the place of
-- (so it has the real size too), and the MultiSubTex goes after it.
fn olib_vrayRandom matName mapping wCm hCm =
(
    local r = VRayUVWRandomizer()
    r.name = matName + " UVW random"
    r.mode_by_element = true
    r.variance_u_min = -0.5; r.variance_u_max = 0.5
    r.variance_v_min = -0.5; r.variance_v_max = 0.5
    r.variance_rot_min = 0; r.variance_rot_max = 0
    if mapping == "realworld" do ( olib_realCoords r.coords wCm hCm; append olib_madeTex r )
    r
)

fn olib_vrayMulti matName tex =
(
    local m = VRayMultiSubTex()
    m.name = matName + " MultiSubTex"
    m.texmap_num = 1
    m.loop_texmaps = true
    m.texmap[1] = tex
    m.random_by_element = true
    m.random_hue = 0.5
    m.random_gamma = 1.0
    m
)

fn olib_vrayMap f role mapping wCm hCm rnd multi matName =
(
    local t = olib_texNode f "vray" role mapping wCm hCm rnd:rnd
    if multi then olib_vrayMulti matName t else t
)

-- The first map of a class inside a material, or undefined.
fn olib_mapInside m cls =
(
    local hit = undefined
    if cls != undefined do try ( local l = getClassInstances cls target:m; if l.count > 0 do hit = l[1] ) catch ()
    hit
)

-- The image with the colour of a material made here: what the viewport shows.
fn olib_colorMap m =
(
    local t = undefined
    for p in #(#baseTexmap, #texmap_diffuse, #base_color_map) while t == undefined where hasProperty m p do t = getProperty m p
    local hit = undefined
    if t != undefined do
        for c in #(CoronaBitmap, VRayBitmap, Bitmaptexture) while hit == undefined do
            if c != undefined do hit = if classOf t == c then t else olib_mapInside t c
    hit
)

-- Shows the colour of a material in the viewports, whatever is wired over it.
fn olib_showColor m =
(
    local t = olib_colorMap m
    if t != undefined do try ( showTextureMap m t true ) catch ()
)

fn olib_specFile keys vals ch =
(
    local i = findItem keys ch
    if i == 0 then undefined else vals[i]
)

-- A PBR material of the engine from its maps.
-- spec: "channel=path|channel=path" with channels color, rough, gloss, refl, metal, normal, normaldx, bump,
-- disp, opacity, emission, transl. Returns the material (assigned to nothing).
-- mapping: "uv", "realworld", "triplanar" or "triplanar_real" (a triplanar of maps with their real size, for those
-- that are not square or when both are wanted). The displacement is wired, and left off.
fn olib_pbrMaterial matName engine spec mapping wCm hCm randomize multi =
(
    local keys = #()
    local vals = #()
    for part in (filterString spec "|") do
    (
        local p = findString part "="
        if p != undefined do ( append keys (substring part 1 (p - 1)); append vals (substring part (p + 1) -1) )
    )
    local fColor = olib_specFile keys vals "color"
    local fRough = olib_specFile keys vals "rough"
    local fGloss = olib_specFile keys vals "gloss"
    local fRefl = olib_specFile keys vals "refl"
    local fMetal = olib_specFile keys vals "metal"
    local fNormal = olib_specFile keys vals "normal"
    local flipG = false
    if fNormal == undefined do ( fNormal = olib_specFile keys vals "normaldx"; flipG = fNormal != undefined )
    local fBump = olib_specFile keys vals "bump"
    local fDisp = olib_specFile keys vals "disp"
    local fOpac = olib_specFile keys vals "opacity"
    local fEmit = olib_specFile keys vals "emission"
    local fTrans = olib_specFile keys vals "transl"
    local m = undefined
    matName = olib_uniqueMatName matName
    olib_madeTex = #()

    if engine == "corona" and CoronaPhysicalMtl != undefined then
    (
        m = CoronaPhysicalMtl name:matName
        -- each channel of the material is wired to its output of the last shared map
        local chain = olib_coronaChain matName mapping wCm randomize multi
        local cm = case mapping of ( "realworld": "realworld"; "triplanar_real": "realworld"; default: "uv" )
        if mapping == "triplanar" and CoronaTriplanar == undefined do cm = mapping
        if fColor != undefined do m.baseTexmap = olib_wireAll chain (olib_texNode fColor engine "color" cm wCm hCm)
        if fRough != undefined then ( m.roughnessMode = 0; m.baseRoughnessTexmap = olib_wireAll chain (olib_texNode fRough engine "data" cm wCm hCm) )
        else if fGloss != undefined do ( m.roughnessMode = 1; m.baseRoughnessTexmap = olib_wireAll chain (olib_texNode fGloss engine "data" cm wCm hCm) )
        if fMetal != undefined do m.metalnessTexmap = olib_wireAll chain (olib_texNode fMetal engine "data" cm wCm hCm)
        if fNormal != undefined then
        (
            local n = CoronaNormal normalMap:(olib_texNode fNormal engine "data" cm wCm hCm)
            n.name = matName + " normal"
            n.flipGreen = flipG
            -- the bump goes in as it is: the normal map goes whole through the triplanar, and wired to it
            -- the bump would close a loop
            if fBump != undefined do ( n.additionalBump = olib_texNode fBump engine "data" cm wCm hCm; n.additionalBumpOn = true )
            m.baseBumpTexmap = olib_wireAll chain n
        )
        else if fBump != undefined do m.baseBumpTexmap = olib_wireAll chain (olib_texNode fBump engine "data" cm wCm hCm)
        if fDisp != undefined do
        (
            m.displacementTexmap = olib_wireAll chain (olib_texNode fDisp engine "data" cm wCm hCm)
            m.displacementTexmapOn = false
            m.displacementMinimum = 0
            m.displacementMaximum = olib_cm 1
        )
        if fOpac != undefined do m.opacityTexmap = olib_wireAll chain (olib_texNode fOpac engine "data" cm wCm hCm)
        if fEmit != undefined do ( m.selfIllumTexmap = olib_wireAll chain (olib_texNode fEmit engine "color" cm wCm hCm); m.selfIllumLevel = 1 )
        if fTrans != undefined do ( m.translucencyColorTexmap = olib_wireAll chain (olib_texNode fTrans engine "color" cm wCm hCm); m.translucencyFraction = 0.5 )
    )
    else if engine == "vray" and VRayMtl != undefined then
    (
        m = VRayMtl name:matName
        -- (the triplanar of V-Ray takes one size for both sides: one that is not square goes with its real size)
        if mapping == "triplanar_real" do mapping = if abs (wCm - hCm) < 0.01 then "triplanar" else "realworld"
        local rnd = if randomize and VRayUVWRandomizer != undefined then olib_vrayRandom matName mapping wCm hCm else undefined
        multi = multi and VRayMultiSubTex != undefined
        if fColor != undefined do m.texmap_diffuse = olib_vrayMap fColor "color" mapping wCm hCm rnd multi matName
        if fRough != undefined or fGloss != undefined or fMetal != undefined or fRefl != undefined do m.reflection = white
        if fRough != undefined then ( m.brdf_useRoughness = true; m.texmap_reflectionGlossiness = olib_vrayMap fRough "data" mapping wCm hCm rnd multi matName )
        else if fGloss != undefined do ( m.brdf_useRoughness = false; m.texmap_reflectionGlossiness = olib_vrayMap fGloss "data" mapping wCm hCm rnd multi matName )
        if fMetal != undefined then m.texmap_metalness = olib_vrayMap fMetal "data" mapping wCm hCm rnd multi matName
        else if fRefl != undefined do m.texmap_reflection = olib_vrayMap fRefl "data" mapping wCm hCm rnd multi matName
        if fNormal != undefined then
        (
            local n = VRayNormalMap normal_map:(olib_vrayMap fNormal "data" mapping wCm hCm rnd multi matName)
            n.name = matName + " normal"
            n.flip_green = flipG
            if fBump != undefined do n.bump_map = olib_vrayMap fBump "data" mapping wCm hCm rnd multi matName
            m.texmap_bump = n
            m.texmap_bump_multiplier = 100
        )
        else if fBump != undefined do m.texmap_bump = olib_vrayMap fBump "data" mapping wCm hCm rnd multi matName
        if fDisp != undefined do ( m.texmap_displacement = olib_vrayMap fDisp "data" mapping wCm hCm rnd multi matName; m.texmap_displacement_on = false )
        if fOpac != undefined do m.texmap_opacity = olib_vrayMap fOpac "data" mapping wCm hCm rnd multi matName
        if fEmit != undefined do m.texmap_self_illumination = olib_vrayMap fEmit "color" mapping wCm hCm rnd multi matName
        if fTrans != undefined do m.texmap_translucent = olib_vrayMap fTrans "color" mapping wCm hCm rnd multi matName
    )
    else
    (
        engine = "max"
        mapping = case mapping of ( "triplanar": "uv"; "triplanar_real": "realworld"; default: mapping )
        m = PhysicalMaterial name:matName
        if fColor != undefined do m.base_color_map = olib_texNode fColor engine "color" mapping wCm hCm
        if fRough != undefined then ( m.roughness_inv = false; m.roughness_map = olib_texNode fRough engine "data" mapping wCm hCm )
        else if fGloss != undefined do ( m.roughness_inv = true; m.roughness_map = olib_texNode fGloss engine "data" mapping wCm hCm )
        if fMetal != undefined do m.metalness_map = olib_texNode fMetal engine "data" mapping wCm hCm
        if fNormal != undefined then
        (
            local n = Normal_Bump normal_map:(olib_texNode fNormal engine "data" mapping wCm hCm)
            n.name = matName + " normal"
            n.flipgreen = flipG
            if fBump != undefined do n.bump_map = olib_texNode fBump engine "data" mapping wCm hCm
            m.bump_map = n
            m.bump_map_amt = 1.0
        )
        else if fBump != undefined do m.bump_map = olib_texNode fBump engine "data" mapping wCm hCm
        if fDisp != undefined do ( m.displacement_map = olib_texNode fDisp engine "data" mapping wCm hCm; m.displacement_map_on = false )
        if fOpac != undefined do m.cutout_map = olib_texNode fOpac engine "data" mapping wCm hCm
    )
    olib_linkSizes olib_madeTex
    olib_madeTex = #()
    olib_showColor m
    m
)

-- What the bridge saw under the mouse on the drop (ops.py works it out with the real window):
-- olib_cursorKnown = true and olib_cursorHit = an object or undefined.
global olib_cursorKnown = false
global olib_cursorHit = undefined

-- The visible object in viewport idx, at pixel (x, y) of its window, or undefined. cw x ch is the size of
-- the window in Windows pixels: on a scaled display (125 %, 150 %...) 3ds Max works in logical pixels, so
-- they are brought to its scale with getViewSize.
fn olib_nodeAtView idx x y cw ch =
(
    local best = undefined
    try
    (
        if idx >= 1 and idx <= viewport.numViews and viewport.activeViewport != idx do viewport.activeViewport = idx
        local vs = getViewSize()
        if cw > 0 and ch > 0 do ( x = x * vs.x / cw; y = y * vs.y / ch )
        local r = mapScreenToWorldRay [x, y]
        local bestD = 1e30
        for h in (intersectRayScene r) do
        (
            local nd = h[1]
            if not nd.isHidden and not nd.isFrozen do
            (
                local d = distance r.pos h[2].pos
                if d < bestD do ( bestD = d; best = nd )
            )
        )
    )
    catch ( format "OpenLibrary: viewport % could not be looked at: %\n" idx (getCurrentException()) )
    best
)

-- The visible object under the mouse in the active viewport, or undefined.
fn olib_nodeUnderCursor =
(
    local best = undefined
    try
    (
        local mp = mouse.pos
        local vs = getViewSize()
        if mp.x >= 0 and mp.y >= 0 and mp.x <= vs.x and mp.y <= vs.y do
        (
            local r = mapScreenToWorldRay mp
            local bestD = 1e30
            for h in (intersectRayScene r) do
            (
                local nd = h[1]
                if not nd.isHidden and not nd.isFrozen do
                (
                    local d = distance r.pos h[2].pos
                    if d < bestD do ( bestD = d; best = nd )
                )
            )
        )
    )
    catch ()
    best
)

-- Puts materials or maps in the active view of the Slate editor. Returns how many.
fn olib_toSlate items =
(
    local n = 0
    try
    (
        if not (sme.IsOpen()) do sme.Open()
        local v = undefined
        try ( v = sme.GetView sme.activeView ) catch ()
        if v == undefined do ( sme.CreateView "OpenLibrary"; v = sme.GetView (sme.GetNumViews()) )
        -- to the right of what the view has (maps are placed to the left of their material)
        local x0 = 0
        local y0 = 0
        local first = true
        for i = 1 to v.GetNumNodes() do
        (
            local p = undefined
            try ( p = (v.GetNode i).position ) catch ()
            if p != undefined do
            (
                if first or p.x > x0 do x0 = p.x
                if first or p.y < y0 do y0 = p.y
                first = false
            )
        )
        if not first do x0 += 700
        local k = 0
        for it in items do
        (
            v.CreateNode it [x0 + (mod k 4) * 700, y0 + ((k / 4) as integer) * 500]
            k += 1
            n += 1
        )
        try ( v.SetSelectedNodes items ) catch ()
        try ( v.ZoomExtents type:#selected ) catch ()
        try ( sme.SetMtlInParamEditor items[items.count] ) catch ()
    )
    catch ( format "OpenLibrary: the Slate editor could not be used: %\n" (getCurrentException()) )
    n
)

-- Puts materials in Slate using the nodes there are: when all of them are in one view, that view is shown
-- and they are selected; otherwise those missing from the active view are added to it.
-- Returns how many are new.
fn olib_slateShow mats =
(
    local added = 0
    try
    (
        if not (sme.IsOpen()) do sme.Open()
        local inView = #()          -- the view of each material (0 = none)
        for m in mats do
        (
            local w = 0
            for i = 1 to sme.GetNumViews() while w == 0 do
            (
                local v = sme.GetView i
                for j = 1 to v.GetNumNodes() while w == 0 do try ( if (v.GetNode j).reference == m do w = i ) catch ()
            )
            append inView w
        )
        local same = inView.count > 0 and inView[1] > 0
        for w in inView where w != inView[1] do same = false
        if same then
            try ( sme.activeView = inView[1] ) catch ()
        else
        (
            local v = sme.GetView sme.activeView
            local missing = #()
            for k = 1 to mats.count where inView[k] != sme.activeView do append missing mats[k]
            if missing.count > 0 do added = olib_toSlate missing
        )
        local v = sme.GetView sme.activeView
        try ( v.SetSelectedNodes mats ) catch ()
        try ( v.ZoomExtents type:#selected ) catch ()
        try ( sme.SetMtlInParamEditor mats[mats.count] ) catch ()
    )
    catch ( format "OpenLibrary: the Slate editor could not be used: %\n" (getCurrentException()) )
    added
)

-- Whether a map has its real size.
fn olib_isReal t =
(
    local r = false
    if t != undefined do
        if hasProperty t #realWorldScale then r = t.realWorldScale
        else if hasProperty t #coords do try ( r = t.coords.realWorldScale ) catch ()
    r
)

-- A mapping box on each object, for a material. mode "box": X x Y x Z cm (width, length, height); "realworld":
-- with Real-World Map Size (the texture gives the size); "triplanar": the size of its triplanar, whose controller the
-- box shares, as a viewport cannot draw a triplanar: the box shows its size there, and follows it when it changes.
-- A material that was in the scene already goes with the mapping it has.
fn olib_fitUvw nodes mat mode xCm yCm zCm =
(
    local ctrl = undefined
    if olib_isReal (olib_colorMap mat) then mode = "realworld"
    else
    (
        local tri = olib_mapInside mat CoronaTriplanar
        local prop = #scale
        if tri == undefined do ( tri = olib_mapInside mat VRayTriplanarTex; prop = #size )
        if tri != undefined do
        (
            mode = "triplanar"
            ctrl = getPropertyController tri prop
            if ctrl == undefined do
            (
                local v = getProperty tri prop
                ctrl = Bezier_Float()
                setPropertyController tri prop ctrl
                setProperty tri prop v
            )
        )
    )
    -- no triplanar to follow (the Physical Material has none): the box of X, Y, Z
    if mode == "triplanar" and ctrl == undefined do mode = "box"
    if mode != "" do for n in nodes do
    (
        try
        (
            local u = undefined
            for md in n.modifiers where md.name == "OpenLibrary UVW" do u = md
            if u == undefined do ( u = Uvwmap name:"OpenLibrary UVW"; addModifier n u )
            -- controllers of its own: the ones it had may be those of the triplanar of another material
            for p in #(#width, #length, #height) do setPropertyController u p (Bezier_Float())
            u.maptype = 4
            u.realWorldMapSize = (mode == "realworld")
            if mode != "realworld" do
            (
                -- always a size first: a new modifier without one takes 1 when it is first drawn, and would write it
                -- in the triplanar
                local xyz = if ctrl == undefined then #(olib_cm xCm, olib_cm yCm, olib_cm zCm) else #(ctrl.value, ctrl.value, ctrl.value)
                u.width = xyz[1]
                u.length = xyz[2]
                u.height = xyz[3]
                if ctrl != undefined do for p in #(#width, #length, #height) do setPropertyController u p ctrl
            )
        )
        catch ( format "OpenLibrary: the mapping of % could not be set: %\n" n.name (getCurrentException()) )
    )
)

-- Takes the mapping box of OpenLibrary off each object; any other modifier stays.
fn olib_dropUvw nodes =
(
    for n in nodes do
    (
        try
        (
            local old = for md in n.modifiers where md.name == "OpenLibrary UVW" and classOf md == Uvwmap collect md
            for md in old do deleteModifier n md
        )
        catch ( format "OpenLibrary: the mapping of % could not be removed: %\n" n.name (getCurrentException()) )
    )
)

-- Whether the mouse is over the open Slate editor (3ds Max decides: its window may be docked).
fn olib_mouseOverSlate =
(
    local r = false
    try
    (
        if sme.IsOpen() do
        (
            local mf = sme.GetMainframe()
            if mf.visible do
            (
                local p = mouse.screenpos
                local a = mf.position
                local s = mf.size
                r = p.x >= a.x and p.y >= a.y and p.x <= a.x + s.x and p.y <= a.y + s.y
            )
        )
    )
    catch ()
    r
)

-- When the Slate editor is open, what was put on the objects is left there too.
fn olib_alsoSlate mats =
(
    local open = false
    try ( open = sme.IsOpen() ) catch ()
    if open then olib_toSlate mats else 0
)

-- The target objects: the one under the mouse (with the whole selection when it is part of it) or the selection.
fn olib_targetNodes target =
(
    local nodes = #()
    if target == "cursor" do
    (
        local hit = if olib_cursorKnown then olib_cursorHit else olib_nodeUnderCursor()
        olib_cursorKnown = false
        olib_cursorHit = undefined
        if hit != undefined do
            nodes = if hit.isSelected then (selection as array) else #(hit)
    )
    if target != "slate" and target != "plane" and nodes.count == 0 do nodes = selection as array
    nodes
)

-- Deals materials out. target: "selection", "cursor" (the object under the mouse, or the selection) or
-- "slate". uvwMode "box" / "realworld" / "triplanar" adds the mapping box (X, Y, Z in cm); "off" takes off the one
-- an earlier material left; "" leaves the objects as they are.
-- Returns "objects|N|name", "slate|N|name" or "none|0|name".
fn olib_putMaterials mats target uvwMode xCm yCm zCm =
(
    local out = "none|0|"
    if mats.count > 0 do
    (
        -- (new ones, from a .mat library say, get a name of their own when the scene has one like it;
        -- one that was in the scene stays as it is)
        for m in mats where not (olib_matKnown m) do try ( m.name = olib_uniqueMatName m.name ) catch ()
        local nodes = olib_targetNodes target
        if target == "slate" then
            out = "slate|" + ((olib_toSlate mats) as string) + "|" + mats[1].name
        else if nodes.count == 0 then
            out = "none|0|" + mats[1].name
        else
        (
            for n in nodes do try ( n.material = mats[1] ) catch ()
            if uvwMode == "off" then olib_dropUvw nodes
            else if uvwMode != "" do olib_fitUvw nodes mats[1] uvwMode xCm yCm zCm
            -- with the editor open, the material shows in its active view too
            local w = if (olib_alsoSlate #(mats[1])) > 0 then "objects+slate" else "objects"
            out = w + "|" + (nodes.count as string) + "|" + mats[1].name
        )
    )
    out
)

-- ---------------------------------------------------------------------------
-- Fake interiors (wParallax / ShadersBOX): an OSL map reads the room's EXR and goes to the self-illumination
-- of a black material; the preview (jpg) is only seen in the viewport.
-- sizeCode "S" / "M" / "L" (the window's width); depthIdx -1 = the depth of the sample scenes.
-- ---------------------------------------------------------------------------
fn olib_interiorMaterial matName engine osl exr preview sizeCode depthIdx =
(
    matName = olib_uniqueMatName matName
    local o = OSLMap()
    o.OSLPath = osl
    o.OSLAutoUpdate = true
    o.name = matName + " OSL"
    try ( o.filename = exr ) catch ()
    local vals = #(0.75, 1.0, 1.25, 1.5, 2.0, 3.0, 4.0, 5.0, 6.0)
    local aIdx = case sizeCode of ( "M": 4; "L": 5; default: 1 )
    local dIdx = if depthIdx >= 0 then depthIdx else (if sizeCode == "S" then 3 else 5)
    -- wParallax_SMP / ADV use drop-downs (indices); jiWindowBox, values
    if matchPattern (filenameFromPath osl) pattern:"wParallax*" then
        ( try ( o.roomDepth = dIdx; o.windowAspect = aIdx ) catch () )
    else
        ( try ( o.roomDepth = vals[dIdx + 1]; o.windowAspect = vals[aIdx + 1] ) catch () )
    local pv = undefined
    if preview != "" do ( pv = Bitmaptexture fileName:preview; pv.name = matName + " preview" )
    local m = undefined
    if engine == "corona" and CoronaPhysicalMtl != undefined then
    (
        m = CoronaPhysicalMtl name:matName
        m.baseColor = black
        m.selfIllumTexmap = o
        m.selfIllumLevel = 1.5
        if pv != undefined do ( m.baseTexmap = pv; m.baseTexmapOn = false )
    )
    else if engine == "vray" and VRayMtl != undefined then
    (
        m = VRayMtl name:matName
        m.diffuse = black
        m.texmap_self_illumination = o
        m.selfIllumination_multiplier = 1.5
        if pv != undefined do ( m.texmap_diffuse = pv; m.texmap_diffuse_on = false )
    )
    else
    (
        m = PhysicalMaterial name:matName
        m.base_color = black
        m.emit_color_map = o
        m.emission = 1.0
    )
    if pv != undefined do try ( showTextureMap m pv true ) catch ()
    m
)

-- The window's upright plane (like those of the sample scenes), where the mouse is on the construction
-- plane or, when the mouse is on no viewport, at the origin.
fn olib_interiorPlane mat wCm hCm =
(
    local pt = [0, 0, 0]
    try
    (
        local mp = mouse.pos
        local vs = getViewSize()
        if mp.x >= 0 and mp.y >= 0 and mp.x <= vs.x and mp.y <= vs.y do pt = gw.getPointOnCP mp
    )
    catch ()
    local p = Plane length:(olib_cm hCm) width:(olib_cm wCm) lengthsegs:1 widthsegs:1
    p.rotation = quat 0.707107 0 0 0.707107
    p.pos = pt + [0, 0, (olib_cm hCm) / 2.0]
    p.name = uniqueName ("OL_" + mat.name + "_")
    p.material = mat
    select p
    p
)

-- target: "selection", "cursor", "slate" or "plane" (makes the window). Without target objects the plane is
-- made, but for "selection". Returns "objects|N|name", "plane|1|name", "slate|N|name" or "none|0|name".
fn olib_putInterior mat target wCm hCm =
(
    local nodes = olib_targetNodes target
    if target == "slate" then
        "slate|" + ((olib_toSlate #(mat)) as string) + "|" + mat.name
    else if nodes.count > 0 then
    (
        for n in nodes do try ( n.material = mat ) catch ()
        local w = if (olib_alsoSlate #(mat)) > 0 then "objects+slate" else "objects"
        w + "|" + (nodes.count as string) + "|" + mat.name
    )
    else if target == "selection" then
        "none|0|" + mat.name
    else
    (
        olib_interiorPlane mat wCm hCm
        "plane|1|" + mat.name
    )
)

-- The materials of a .mat library (without opening it in the editor).
fn olib_matLibMaterials f =
(
    local out = #()
    try ( local lib = loadTempMaterialLibrary f; if lib != undefined do for m in lib do append out m ) catch ()
    out
)

format "OpenLibrary: materials loaded\n"
