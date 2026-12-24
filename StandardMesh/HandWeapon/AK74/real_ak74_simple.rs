subshader "real_ak74_simple_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1.0 1.0 1.0;
	texture "texture/Handweapon/AK47/ak47simple";
}

subshader "real_ak74_simple_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 1.0 1.0 1.0;
	materialSpecular 0.105882 0.105882 0.105882;
	materialSpecularPower 12.5;
	envmap true;
	texture "texture/Handweapon/AKS-74U/aks74u";
}

