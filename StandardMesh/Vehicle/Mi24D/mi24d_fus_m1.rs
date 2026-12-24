subshader "mi24d_fus_Material0" "StandardMesh/Default"
{
	lighting true;
	materialDiffuse 1 1 1;
	lightingSpecular false;
	texture "texture/Vehicle/Mi24D/Mi24D";
	envmap true;
	twosided true;
}
subshader "mi24d_fus_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 1 1 1;
	materialSpecular 0.0627451 0.0627451 0.0627451;
	materialSpecularPower 12.5;
	texture "texture/Vehicle/Mi24D/Mi24D_glass";
	envmap true;
	transparent true;
}
subshader "mi24d_fus_Material2" "StandardMesh/Default"
{
	lighting true;
	materialDiffuse 1 1 1;
	lightingSpecular false;
	texture "texture/Vehicle/Mi24D/mi24d";
}