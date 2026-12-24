subshader "at2_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1 1 1;
	texture "texture/Weapon/Rocket_At2/at2";
}

subshader "at2_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1 1 1;
	envmap true;
	twosided true;
	texture "texture/Weapon/Rocket_At2/at2";
}
