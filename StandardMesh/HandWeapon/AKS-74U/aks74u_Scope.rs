subshader "MP5SD_main_Material2" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 1.0 1.0 1.0;
	materialSpecular 1.0 1.0 1.0;
	materialSpecularPower 12.5;
	transparent true;
	twosided true;
	envmap true;
	texture "texture/Handweapon/AKS-74U/aks74u_scope";
}

subshader "MP5SD_main_Material3" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 1.0 1.0 1.0;
	materialSpecular 0.0 0.0 0.0;
	materialSpecularPower 12.5;
	envmap true;
	texture "texture/Handweapon/AKS-74U/aks74u_scope";
}

