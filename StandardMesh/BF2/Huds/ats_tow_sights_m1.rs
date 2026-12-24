subshader "ats_tow_sights_m1_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1 1 1;
	texture "texture/BF2/Weapons/scopetexture_c";
}

subshader "ats_tow_sights_m1_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1 1 1;
	texture "texture/BF2/Weapons/scopetexture_c";
	transparent true;
	depthwrite false;
}