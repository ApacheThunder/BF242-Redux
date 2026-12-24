subshader "UH-60_Prop_Blur_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 1 1 1;
	materialSpecular 0.458824 0.458824 0.458824;
	materialSpecularPower 12.5;
	texture "Texture/Vehicle/UH-60/UH-60";
}

subshader "UH-60_Prop_Blur_Material1" "StandardMesh/Default"
{
	lighting false;
	transparent true;
	twosided true;
	depthWrite false;
 	texture "texture/Vehicle/Ah64/AH64_Prop_Blur";
}

