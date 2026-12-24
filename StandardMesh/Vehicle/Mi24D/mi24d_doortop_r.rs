subshader "mi24d_doortop_r_Material0" "StandardMesh/Default"
{
	lighting true;
	materialDiffuse 1 1 1;
	lightingSpecular false;
	texture "texture/Vehicle/Mi24D/Mi24D";
	envmap true;
	twosided true;
}
subshader "mi24d_doortop_r_Material1" "StandardMesh/Default"
{
	lighting true;
	materialDiffuse 1 1 1;
	lightingSpecular false;
	envmap true;
	transparent true;
	twosided true;
	texture "texture/Vehicle/Mi24D/mi24d_glass";
}