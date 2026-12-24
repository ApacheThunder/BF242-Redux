subshader "mi24d_prop_blur_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 1 1 1;
	materialSpecular 0.458824 0.458824 0.458824;
	materialSpecularPower 12.5;
	texture "texture/Vehicle/Mi24D/Mi24D";
}


subshader "mi24d_prop_blur_Material1" "StandardMesh/Default"
{
	lighting false;
	twosided true;
	depthWrite false;
	transparent true;
	texture "texture/Vehicle/Ah64/AH64_Prop_Blur";
}