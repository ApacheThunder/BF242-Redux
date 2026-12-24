subshader "mi24d_wreck_Material0" "StandardMesh/Default"
{
	lighting true;
	materialDiffuse 1 1 1;
	lightingSpecular false;
	texture "texture/Vehicle/Mi24D/Mi24d_wreck";
}
subshader "mi24d_wreck_Material1" "StandardMesh/Default"
{
	lighting true;
	materialDiffuse 1 1 1;
	lightingSpecular false;
	envmap true;
	transparent true;
	texture "texture/Vehicle/Mi24D/mi24d_glass";
}
subshader "mi24d_wreck_Material2" "StandardMesh/Default"
{
	lighting true;
	materialDiffuse 1 1 1;
	lightingSpecular false;
	envmap true;
	twosided true;
	texture "texture/Vehicle/Mi24D/Mi24d_wreck";
}
