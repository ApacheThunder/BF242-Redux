subshader "ah64_fus_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1 1 1;
	envmap true;
	texture "texture/Vehicle/Ah64/ah64";
}

subshader "ah64_fus_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1 1 1;
	transparent true;
	twosided true;
	envmap true;
	texture "texture/Vehicle/Ah64/ah64";
}

