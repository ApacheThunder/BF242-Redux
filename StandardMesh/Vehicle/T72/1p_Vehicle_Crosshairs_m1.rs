subshader "AC-130_Sight_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1.0 1.0 1.0;
	transparent true;
	twosided true;
	depthwrite true;
	texture "Texture/vehicle/Huds/blur_cockpit";
}

subshader "AC-130_Sight_Material1" "StandardMesh/Default"
{
	lighting false;
	lightingSpecular false;
	transparent true;
	depthwrite false;
	texture "texture/vehicle/Huds/Type98crosshair";
}

