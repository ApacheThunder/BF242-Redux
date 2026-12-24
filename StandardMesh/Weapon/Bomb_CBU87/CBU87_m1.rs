subshader "cbu87_m1_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialSpecular 0.125 0.125 0.125;
	materialSpecularPower 12.5;
	materialDiffuse 1 1 1;
	envmap true;
	texture "texture/Weapon/Bomb_CBU87/cbu87";
}

subshader "cbu87_m1_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialSpecular 0.125 0.125 0.125;
	materialSpecularPower 12.5;
	materialDiffuse 1 1 1;
	twosided true;
	depthWrite false;
	envmap true;
	texture "texture/Weapon/Bomb_CBU87/cbu87";
}

