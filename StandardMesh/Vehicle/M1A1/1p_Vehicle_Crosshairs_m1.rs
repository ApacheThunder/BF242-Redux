subshader "AC-130_Sight_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1.0 1.0 1.0;
	transparent true;
	twosided true;
	depthwrite false;
	texture "Texture/vehicle/Huds/blur_cockpit";
}

subshader "AC-130_Sight_Material1" "StandardMesh/Default"
{
	lighting false;
	lightingSpecular false;
	materialDiffuse 0 0 0;
	transparent true;
	materialSpecular 0.572549 1.0 0.572549;
	materialSpecularPower 12.5;
	blendSrc sourceAlpha; 
	blendDest one;
	depthwrite false;
	alphaTestRef 0.7;
	texture "texture/vehicle/Huds/M1A1crosshair";
}

