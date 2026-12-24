subshader "ah64_wreck_Material0" "StandardMesh/Default"
{	
	lighting true;
	materialDiffuse 1 1 1;
	lightingSpecular false;
	texture "texture/Vehicle/Ah64/ah64_wreck";
}
subshader "ah64_wreck_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1 1 1;
	transparent true;
	twosided true;
	envmap true;
	texture "texture/Vehicle/Ah64/ah64_wreck";
}
