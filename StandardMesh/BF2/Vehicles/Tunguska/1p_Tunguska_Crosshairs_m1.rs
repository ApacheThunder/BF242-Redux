subshader "1p_Tunguska_Crosshairs_m1_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1.0 1.0 1.0;
	transparent true;
	twosided true;
	depthwrite true;
	texture "Texture/vehicle/Huds/blur_cockpit";
}

subshader "1p_Tunguska_Crosshairs_m1_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 0.0 0.0 0.0;
	materialSpecular 0.572549 1.0 0.572549;
	materialSpecularPower 12.5;
	transparent true;
	blendSrc sourceAlpha;
	blendDest one;
	depthwrite true;
	alphaTestRef 0.7;
	texture "texture/BF2/Vehicles/Tunguska/tunguska_crosshair";
}

