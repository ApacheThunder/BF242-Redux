subshader "Mi8_Prop_Blur_Material0" "StandardMesh/Default"
{
	lighting true;
	materialDiffuse 1 1 1;
	lightingSpecular false;
	texture "texture/Vehicle/Mi8/mi8-skin";
}

subshader "mi24d_prop_blur_Material0" "StandardMesh/Default"
{
	lighting true;
	materialDiffuse 1 1 1;
	lightingSpecular false;
	texture "texture/Vehicle/Mi24D/Mi24D";
}

subshader "mi24d_prop_blur_Material1" "StandardMesh/Default"
{
	lighting false;
	transparent true;
	twosided true;
	depthWrite false;
	texture "texture/Vehicle/AH64/AH64_Prop_Blur";
}

