subshader "ah64_fus_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1 1 1;
	transparent true;
	twosided true;
	envmap true;
	texture "texture/Vehicle/Ah64/lod_ah64";
}

subshader "ah64_fus_Material1" "StandardMesh/Default"
{
	lighting false;
	lightingSpecular false;
	materialDiffuse 1 1 1;
	texture "texture/Vehicle/Ah64/lod_ah64";
}

