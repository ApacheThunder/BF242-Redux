subshader "ak47_main_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 1 1 1;
	materialSpecular 0.105882 0.105882 0.105882;
	materialSpecularPower 12.5;
	envmap true;
	texture "texture/Handweapon/AK47/ak47";
}
subshader "ak47_main_Material1" "StandardMesh/Default"
{
	lighting true;
	materialDiffuse 0.588 0.588 0.588;
	lightingSpecular false;
	texture "texture/Handweapon/AK47/gp30";
}