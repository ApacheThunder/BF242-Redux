subshader "hellfire_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 1 1 1;
	materialSpecular 0.156863 0.156863 0.156863;
	materialSpecularPower 30;
	texture "texture/Weapon/Hellfire/hellfire";
}

subshader "hellfire_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1 1 1;
	twosided true;
	texture "texture/Weapon/Hellfire/hellfire";
}
