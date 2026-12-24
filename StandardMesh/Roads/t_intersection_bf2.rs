subshader "t_intersection_Material0" "StandardMesh/Default"
{
	lighting false;
	lightingSpecular false;
	materialDiffuse 0.588 0.588 0.588;
	texture "texture/tarmac_mirror";
	alphaTestRef 0.45;
}

subshader "t_intersection_Material1" "StandardMesh/Default"
{
	lighting false;
	lightingSpecular false;
	materialDiffuse 0.588 0.588 0.588;
	texture "texture/tarmac_intersection";
	alphaTestRef 0.45;
}

