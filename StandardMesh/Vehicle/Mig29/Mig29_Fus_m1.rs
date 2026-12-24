subshader "Mig29_Fus_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 0.588235 0.588235 0.588235;
	materialSpecular 0.9 0.9 0.9;
	materialSpecularPower 67.0;
	texture "texture/Vehicle/Mig29/Mig29";
}

subshader "Mig29_Fus_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 0.588 0.588 0.588;
	materialSpecular 0.0627451 0.0627451 0.0627451;
	materialSpecularPower 12.5;
	transparent true;
	twosided true;
	envmap true;
	texture "texture/Vehicle/Mig29/Mig29_Glass";
}

subshader "Mig29_Fus_Material2" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 0.588235 0.588235 0.588235;
	materialSpecular 0.9 0.9 0.9;
	materialSpecularPower 67.0;
	twosided true;
	texture "texture/Vehicle/Mig29/Mig29";
}

subshader "Mig29_Fus_Material3" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 0.588235 0.588235 0.588235;
	texture "texture/Vehicle/Mig29/Mig29_minipit";
}

subshader "Mig29_Fus_Material4" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 0.588235 0.588235 0.588235;
	twosided true;
	texture "texture/Vehicle/Mig29/Mig29_minipit";
}

