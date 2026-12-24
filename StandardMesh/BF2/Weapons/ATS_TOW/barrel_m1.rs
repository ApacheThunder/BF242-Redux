subshader "barrel_m1_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1 1 1;
	texture "texture/BF2/Weapons/ATS_TOW/ats_tow_c";
}

subshader "barrel_m1_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1 1 1;
	texture "texture/BF2/Weapons/ATS_TOW/ats_tow_a";
	transparent false;
	envmap true;
}

