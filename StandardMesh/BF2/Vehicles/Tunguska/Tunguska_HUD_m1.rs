subshader "Tunguska_HUD_m1_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1 1 1;
	texture "texture/BF2/Vehicles/blur_cockpit";
	transparent false;
	alphaTestRef 0;
}

subshader "Tunguska_HUD_m1_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1 1 1;
	texture "texture/BF2/Vehicles/blur_cockpit";
	transparent true;
	depthwrite false;
}