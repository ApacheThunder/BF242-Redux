subshader "H6_MainRotor_Blur_Material0" "StandardMesh/Default"
{
	lighting true;
	materialDiffuse 1 1 1;
	lightingSpecular false;
	texture "texture/Vehicle/H-6/H6_Main";
}

subshader "H6_MainRotor_Blur_Material1" "StandardMesh/Default"
{
	lighting false;
	transparent true;
	twosided true;
	depthWrite false;
 	texture "texture/Vehicle/Ah64/AH64_Prop_Blur";
}

