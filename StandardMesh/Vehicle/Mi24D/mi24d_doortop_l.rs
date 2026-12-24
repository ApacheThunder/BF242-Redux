subshader "mi24d_doortop_l_Material0" "StandardMesh/Default"
{
	lighting true;
	materialDiffuse 1 1 1;
	lightingSpecular false;
	texture "texture/Vehicle/Mi24D/Mi24D";
	envmap true;
	twosided true;
}
subshader "mi24d_doortop_l_Material1" "StandardMesh/Default"
{
	lighting true;
	materialDiffuse 1 1 1;
	envmap true;
	transparent true;
	twosided true;
	lightingSpecular false;
	texture "texture/Vehicle/Mi24D/mi24d_glass";
}