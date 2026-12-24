subshader "xp2_highwayfence_01_bf2_Material0" "StandardMesh/Default"
{
	lighting false;
	lightingSpecular false;
	materialDiffuse 1 1 1;
	texture "texture/common_01_de";
}

subshader "xp2_highwayfence_01_bf2_Material1" "StandardMesh/Default"
{
	lighting false;
	lightingSpecular false;
	materialDiffuse 1 1 1;
	texture "texture/common_alpha_01_de";
	alphaTestRef 0.45;
}