subshader "BMP2_sight_AP_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1.0 1.0 1.0;
	texture "texture/1p_TankB_GunnerF_I";
}

subshader "BMP2_sight_AP_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1.0 1.0 1.0;
	texture "texture/1p_TankB_GunnerA_I";
}

subshader "BMP2_sight_AP_Material2" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1.0 1.0 1.0;
	transparent true;
	depthwrite false;
	texture "texture/RealMod/M2A3_gunner_HE";
}

