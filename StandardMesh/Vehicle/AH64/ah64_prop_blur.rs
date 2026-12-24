subshader "ah64_prop_blur_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 1 1 1;
	materialSpecular 0.458824 0.458824 0.458824;
	materialSpecularPower 12.5;
	texture "texture/Vehicle/Ah64/ah64";
}

subshader "ah64_prop_blur_Material0" "StandardMesh/Default"
{
	lighting false;
	transparent true;
	twosided true;
	depthWrite false;
	texture "texture/Vehicle/Ah64/AH64_Prop_Blur";
}



